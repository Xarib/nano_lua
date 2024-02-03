use std::{str::Chars, iter::Peekable};
use phf::phf_set;


static TOKEN_CHAR: phf::Set<char> = phf_set! {
    '+', '-', '*', '/', '%', '^', '#',
    '&', '~', '|', '<', '>', '=',
    '(', ')', '{', '}', '[', ']',
    ';', ':', ',', '.',
};

static RESERVED_TOKENS: phf::Set<&'static str> = phf_set! {
    "+", "-", "*", "/", "%", "^", "#",
    "&", "~", "|", "<<", ">>", "//",
    "==", "~=", "<=", ">=", "<", ">", "=",
    "(", ")", "{", "}", "[", "]", "::",
    ";", ":", ",", ".", "..", "..."
};


#[derive(Debug)]
pub struct Lexer<'a> {
    input: &'a str,
    chars: Peekable<Chars<'a>>,
    lex_start: usize,
    line: usize,
    line_start: usize,
}

impl Lexer<'_> {
    pub fn from(input: &str) -> Lexer {
        Lexer { 
            input,
            chars: input.chars().peekable(),
            lex_start: 0,
            line: 0, 
            line_start: 0,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Lexeme<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        // let mut size: usize = 1;
        match self.chars.next() {
            None => None,
            Some(mut current_char) => {
                while current_char.is_whitespace() {
                    current_char = match self.chars.next() {
                        Some(c) => {
                            self.lex_start += 1; 
                            c
                        },
                        None => return None,
                    };
                }

                // Non whitespace from here

                match current_char {
                    '"' => self.process_string('"'),
                    '\'' => self.process_string('\''),
                    current_char if TOKEN_CHAR.contains(&current_char) => {
                        self.process_token()
                    },
                    _ => self.process_word_like(),
                }
            }
        }
    }
}

impl<'a> Lexer<'a>  {
    fn process_lexeme(&mut self, value: &'a str) -> Lexeme<'a> {
        let lex = Lexeme {
            kind: LexemeKind::Name(value),
            line: self.line,
            line_pos: self.lex_start - self.line_start,
        };

        self.lex_start += value.len();

        lex
    }

    fn get_val(&self, lex_size: usize) -> &'a str {
        &self.input[self.lex_start..self.lex_start + lex_size]
    }

    fn process_last(&mut self) -> Option<Lexeme<'a>> {
        let rest = &self.input[self.lex_start..];

        let lex = if !rest.is_empty() {
            Some(self.process_lexeme(rest))
        } else {
            None
        };

        self.lex_start = self.input.len();

        return lex;
    }

    /// Staring from current char
    fn process_word_like(&mut self) -> Option<Lexeme<'a>> {
        let mut size: usize = 1;
        loop {
            match self.chars.peek() {
                Some(next_char) if next_char.is_whitespace() => {
                    return Some(self.process_lexeme(self.get_val(size)));
                },
                Some(next_char) if TOKEN_CHAR.contains(next_char) => {
                    return Some(self.process_lexeme(self.get_val(size)));
                },
                Some('"') | Some('\'') => {
                    return Some(self.process_lexeme(self.get_val(size)));
                },
                Some(_) => {
                    _ = self.chars.next();
                    size += 1
                },
                None => return self.process_last(),
            }
        }
    }

    /// Staring from current char
    fn process_token(&mut self) -> Option<Lexeme<'a>> {
        let mut size: usize = 1;
        loop {
            match self.chars.peek() {
                Some(next_char) if !TOKEN_CHAR.contains(next_char) => {
                    return Some(self.process_lexeme(self.get_val(size)));
                },
                Some('"') | Some('\'') => {
                    return Some(self.process_lexeme(self.get_val(size)));
                },
                // No use of get_val because of mutual borrow error.
                Some(_) if !RESERVED_TOKENS.contains(&self.input[self.lex_start..self.lex_start + size + 1]) => {
                    return Some(self.process_lexeme(self.get_val(size)));
                },
                Some(_) => {
                    _ = self.chars.next();
                    size += 1
                },
                None => return self.process_last(),
            }
        }
    }

    /// Staring from first delimiter
    fn process_string(&mut self, current_delim: char) -> Option<Lexeme<'a>> {
        let mut size: usize = 1;
        loop {
            match self.chars.next() {
                Some('\\') => {
                    _ = self.chars.next(); // Skip next delimiter
                    size += 2
                },
                Some(c) if c == current_delim => {
                    return Some(self.process_lexeme(self.get_val(size + 1)));
                },
                Some(_) => {
                    size += 1
                },
                None => return self.process_last(),
            }
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum LexemeKind<'a> {
    /// ^[a-zA-Z_][a-zA-Z_0-9]* and not a keyword
    Name(&'a str),
    /// Nummerical value,
    Number(& 'a str),
    /// Primarly to preserve spacing and lines.
    /// Includes string delimiters.
    StringContent(&'a str),
    /// Anything literal in the grammar. nil | false | + | ... | end | and co.
    /// Takes the biggest variant possible
    Literal(&'a str),
}

#[derive(Debug)]
pub struct Lexeme<'a> {
    kind: LexemeKind<'a>,
    line: usize,
    line_pos: usize,
}


#[cfg(test)]
mod tests {
    use core::panic;

    use super::*;
    use test_case::{test_case, test_matrix};

    fn sequence_equal<T: PartialEq>(a: &[T], b: &[T]) -> bool {
        let matching = a.iter().zip(b.iter()).filter(|&(a, b)| a == b).count();
        matching == a.len() && matching == b.len()
    }

    #[test_case("w", &[LexemeKind::Name("w")]; "single char")]
    #[test_case("  w  ", &[LexemeKind::Name("w")]; "single char space around")]
    #[test_case("word", &[LexemeKind::Name("word")]; "single word")]
    #[test_case("  word  ", &[LexemeKind::Name("word")]; "single word space around")]
    fn lex_single_word(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("a b", &[LexemeKind::Name("a"), LexemeKind::Name("b")]; "char")]
    #[test_case("  a b  ", &[LexemeKind::Name("a"), LexemeKind::Name("b")]; "char space around")]
    #[test_case("one two", &[LexemeKind::Name("one"), LexemeKind::Name("two")]; "words")]
    #[test_case("  one   two  ", &[LexemeKind::Name("one"), LexemeKind::Name("two")]; "words space around")]
    fn lex_multi_word(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("+", &[LexemeKind::Name("+")]; "standalone")] #[test_case("  +  ", &[LexemeKind::Name("+")]; "standalone with space")]
    #[test_case("+2", &[LexemeKind::Name("+"), LexemeKind::Name("2")]; "start no space")]
    #[test_case("  +2", &[LexemeKind::Name("+"), LexemeKind::Name("2")]; "start with preceeding space")]
    #[test_case("  + 2", &[LexemeKind::Name("+"), LexemeKind::Name("2")]; "start with space around")]
    #[test_case("1+", &[LexemeKind::Name("1"), LexemeKind::Name("+")]; "end no space")]
    #[test_case("1+  ", &[LexemeKind::Name("1"), LexemeKind::Name("+")]; "end with preceeding space")]
    #[test_case("1 +  ", &[LexemeKind::Name("1"), LexemeKind::Name("+")]; "end with space around")]
    #[test_case("1+2", &[LexemeKind::Name("1"), LexemeKind::Name("+"), LexemeKind::Name("2")]; "in between with no space")]
    #[test_case("1 + 2", &[LexemeKind::Name("1"), LexemeKind::Name("+"), LexemeKind::Name("2")]; "in between with space between")]
    #[test_case("  1   +  2  ", &[LexemeKind::Name("1"), LexemeKind::Name("+"), LexemeKind::Name("2")]; "in between with space around")]
    fn lex_token_1_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("==", &[LexemeKind::Name("==")]; "standalone")]
    #[test_case("  ==  ", &[LexemeKind::Name("==")]; "standalone with space")]
    #[test_case("==2", &[LexemeKind::Name("=="), LexemeKind::Name("2")]; "start no space")]
    #[test_case("  ==2", &[LexemeKind::Name("=="), LexemeKind::Name("2")]; "start with preceeding space")]
    #[test_case("  == 2", &[LexemeKind::Name("=="), LexemeKind::Name("2")]; "start with space around")]
    #[test_case("1==", &[LexemeKind::Name("1"), LexemeKind::Name("==")]; "end no space")]
    #[test_case("1==  ", &[LexemeKind::Name("1"), LexemeKind::Name("==")]; "end with preceeding space")]
    #[test_case("1 ==  ", &[LexemeKind::Name("1"), LexemeKind::Name("==")]; "end with space around")]
    #[test_case("1==2", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("2")]; "in between with no space")]
    #[test_case("1 == 2", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("2")]; "in between with space between")]
    #[test_case("  1   ==  2  ", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("2")]; "in between with space around")]
    fn lex_token_2_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("...", &[LexemeKind::Name("...")]; "standalone")] 
    #[test_case("  ...  ", &[LexemeKind::Name("...")]; "standalone with space")]
    #[test_case("...2", &[LexemeKind::Name("..."), LexemeKind::Name("2")]; "start no space")]
    #[test_case("  ...2", &[LexemeKind::Name("..."), LexemeKind::Name("2")]; "start with preceeding space")]
    #[test_case("  ... 2", &[LexemeKind::Name("..."), LexemeKind::Name("2")]; "start with space around")]
    #[test_case("1...", &[LexemeKind::Name("1"), LexemeKind::Name("...")]; "end no space")]
    #[test_case("1...  ", &[LexemeKind::Name("1"), LexemeKind::Name("...")]; "end with preceeding space")]
    #[test_case("1 ...  ", &[LexemeKind::Name("1"), LexemeKind::Name("...")]; "end with space around")]
    #[test_case("1...2", &[LexemeKind::Name("1"), LexemeKind::Name("..."), LexemeKind::Name("2")]; "in between with no space")]
    #[test_case("1 ... 2", &[LexemeKind::Name("1"), LexemeKind::Name("..."), LexemeKind::Name("2")]; "in between with space between")]
    #[test_case("  1   ...  2  ", &[LexemeKind::Name("1"), LexemeKind::Name("..."), LexemeKind::Name("2")]; "in between with space around")]
    fn lex_token_3_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("===", &[LexemeKind::Name("=="), LexemeKind::Name("=")]; "standalone")] 
    #[test_case("  ===  ", &[LexemeKind::Name("=="), LexemeKind::Name("=")]; "standalone with space")]
    #[test_case("===2", &[LexemeKind::Name("=="), LexemeKind::Name("="), LexemeKind::Name("2")]; "start no space")]
    #[test_case("  ===2", &[LexemeKind::Name("=="), LexemeKind::Name("="), LexemeKind::Name("2")]; "start with preceeding space")]
    #[test_case("  === 2", &[LexemeKind::Name("=="), LexemeKind::Name("="), LexemeKind::Name("2")]; "start with space around")]
    #[test_case("1===", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("=")]; "end no space")]
    #[test_case("1===  ", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("=")]; "end with preceeding space")]
    #[test_case("1 ===  ", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("=")]; "end with space around")]
    #[test_case("1===2", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("="), LexemeKind::Name("2")]; "in between with no space")]
    #[test_case("1 === 2", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("="), LexemeKind::Name("2")]; "in between with space between")]
    #[test_case("  1   ===  2  ", &[LexemeKind::Name("1"), LexemeKind::Name("=="), LexemeKind::Name("="), LexemeKind::Name("2")]; "in between with space around")]
    fn lex_always_biggest_possible(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("\"content\"", &[LexemeKind::Name("\"content\"")]; "standalone")]
    #[test_case("  \"content\"  ", &[LexemeKind::Name("\"content\"")]; "standalone with space")]
    #[test_case("\"content\"b", &[LexemeKind::Name("\"content\""), LexemeKind::Name("b")]; "start no space")]
    #[test_case("  \"content\"b", &[LexemeKind::Name("\"content\""), LexemeKind::Name("b")]; "start with preceeding space")]
    #[test_case("  \"content\" b", &[LexemeKind::Name("\"content\""), LexemeKind::Name("b")]; "start with space around")]
    #[test_case("a\"content\"", &[LexemeKind::Name("a"), LexemeKind::Name("\"content\"")]; "end no space")]
    #[test_case("a\"content\"  ", &[LexemeKind::Name("a"), LexemeKind::Name("\"content\"")]; "end with preceeding space")]
    #[test_case("a \"content\"  ", &[LexemeKind::Name("a"), LexemeKind::Name("\"content\"")]; "end with space around")]
    #[test_case("a\"content\"b", &[LexemeKind::Name("a"), LexemeKind::Name("\"content\""), LexemeKind::Name("b")]; "in between with no space")]
    #[test_case("a \"content\" b", &[LexemeKind::Name("a"), LexemeKind::Name("\"content\""), LexemeKind::Name("b")]; "in between with space between")]
    #[test_case("  a   \"content\"  b  ", &[LexemeKind::Name("a"), LexemeKind::Name("\"content\""), LexemeKind::Name("b")]; "in between with space around")]
    fn lex_string_with_double_quote_around_letters(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("''", &[LexemeKind::Name("''")]; "standalone")]
    #[test_case("  ''  ", &[LexemeKind::Name("''")]; "standalone with space")]
    #[test_case("'')", &[LexemeKind::Name("''"), LexemeKind::Name(")")]; "start no space")]
    #[test_case("  '')", &[LexemeKind::Name("''"), LexemeKind::Name(")")]; "start with preceeding space")]
    #[test_case("  '' )", &[LexemeKind::Name("''"), LexemeKind::Name(")")]; "start with space around")]
    #[test_case("(''", &[LexemeKind::Name("("), LexemeKind::Name("''")]; "end no space")]
    #[test_case("(''  ", &[LexemeKind::Name("("), LexemeKind::Name("''")]; "end with preceeding space")]
    #[test_case("( ''  ", &[LexemeKind::Name("("), LexemeKind::Name("''")]; "end with space around")]
    #[test_case("('')", &[LexemeKind::Name("("), LexemeKind::Name("''"), LexemeKind::Name(")")]; "in between with no space")]
    #[test_case("( '' )", &[LexemeKind::Name("("), LexemeKind::Name("''"), LexemeKind::Name(")")]; "in between with space between")]
    #[test_case("  (   ''  )  ", &[LexemeKind::Name("("), LexemeKind::Name("''"), LexemeKind::Name(")")]; "in between with space around")]
    fn lex_empty_string_with_single_quote_around_token(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_matrix(
        ['\u{0022}', '\u{0027}'],
        ["content", "  should\npreserve\n\tspacing  ", "if true then\n    print(1)\nelse\n    print(0)\nend"]
    )]
        // TODO ä, and 😂. "size += 1" is naive: https://doc.rust-lang.org/book/ch08-02-strings.html
        // also. Char does not include everything in UTF-8.
    fn lex_string_preserve_string_content(delimiter: char, content: &'static str) {
        let input = format!("{delimiter}{content}{delimiter}");
        let expected = [LexemeKind::Name(&input)];

        let lexer = Lexer::from(&input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        println!(":{}:", input);
        println!(":{:?}:", expected);
        println!(":{:?}:", values);
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("\' \", \\\", \\' \'", &[LexemeKind::Name("\' \", \\\", \\' \'")]; "single quote")]
    #[test_case("\" ', \\', \\\" \"", &[LexemeKind::Name("\" ', \\', \\\" \"")]; "double quote")]
    #[test_case("'\\f'", &[LexemeKind::Name("'\\f'")]; "escape other chars")]
    fn lex_string_preserve_escapeings(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }
}
