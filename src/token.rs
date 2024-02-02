use std::{str::Chars, char};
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

const fn is_str_delim(c: char) -> bool {
    c == '\"' || c == '\''
}


#[derive(Debug)]
pub struct Lexer<'a> {
    input: &'a str,
    chars: Chars<'a>,
    lex_start: usize,
    lex_size: usize,
    token_mode: bool,
    string_mode: bool,
    string_start: bool,
    string_end: bool,
    line: usize,
    line_start: usize,
}

impl Lexer<'_> {
    pub fn from(input: &str) -> Lexer {
        Lexer { 
            input,
            chars: input.chars(),
            lex_start: 0,
            lex_size: 0,
            token_mode: false,
            string_mode: false,
            string_start: false,
            string_end: false,
            line: 0, 
            line_start: 0,
        }
    }

}

impl<'a> Lexer<'a>  {
    fn create_lexeme(&self) -> Lexeme<'a> {
        Lexeme {
            kind: LexemeKind::Name(self.get_val()),
            line: self.line,
            line_pos: self.lex_start - self.line_start,
        }
    }

    fn get_val(&self) -> &'a str {
        &self.input[self.lex_start..self.lex_start + self.lex_size]
    }

    fn val_empty(&self) -> bool {
        self.lex_size == 0
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Lexeme<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.lex_start >= self.input.len() {
            return None;
        }

        let mut lex_start_offset: usize = 0;
        let mut lex_new_init_size: usize = 1;

        // DO NOT early return in this loop.
        // Break out of the loop depending on the current char and state and create a lexemen with the 
        // preceeding text when it makes sense.
        //
        // Ah yes, very peak programming...
        // and why is yield not stabalized
        while let Some(current_char) = self.chars.next() {
            println!("'{}'|'{}'", self.get_val(), current_char);

            if self.string_start {
                self.string_start = false;
                break;
            }

            if self.string_end {
                self.string_end = !self.string_end;
                
                if current_char.is_whitespace() {
                    lex_start_offset = 1;
                    lex_new_init_size = 0;
                }

                break;
            }

            if self.string_mode && !is_str_delim(current_char) {
                self.lex_size += 1;

                continue;
            }

            if is_str_delim(current_char) {
                self.string_start = !self.string_mode;
                self.string_end = self.string_mode;
                self.string_mode = !self.string_mode;

                // Allow empty string content
                if !self.val_empty() || !self.string_mode {
                    break;
                }
            } else if current_char.is_whitespace() {
                self.token_mode = false;

                if !self.val_empty() {
                    lex_start_offset = 1;
                    lex_new_init_size = 0;
                    break;
                } else {
                    self.lex_start += 1;
                    continue;
                }
            } else if !self.token_mode && TOKEN_CHAR.contains(&current_char) {
                self.token_mode = true;

                if !self.val_empty() {
                    break;
                }
            } else if self.token_mode && !RESERVED_TOKENS.contains(&self.input[self.lex_start..self.lex_start + self.lex_size + 1]){
                self.token_mode = TOKEN_CHAR.contains(&current_char);
                break;
            }

            self.lex_size += 1;
        }

        // No items left && empty
        if self.val_empty() {
            return None;
        }

        println!("Create: '{}'", self.get_val());

        // Always non empty string
        let lex = self.create_lexeme();
        self.lex_start += self.lex_size + lex_start_offset;
        self.lex_size = lex_new_init_size;

        println!("Next start: '{}'", self.lex_start);
        Some(lex)
    }
}

#[derive(PartialEq, Debug)]
pub enum LexemeKind<'a> {
    /// ^[a-zA-Z_][a-zA-Z_0-9]* and not a keyword
    Name(&'a str),
    /// Nummerical value,
    Number(& 'a str),
    /// Primarly to preserve spacing and lines.
    /// "exmpale string content" without "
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

    #[test_case("+", &[LexemeKind::Name("+")]; "standalone")] 
    #[test_case("  +  ", &[LexemeKind::Name("+")]; "standalone with space")]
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

    #[test_case("\"c\"", &[LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\"")]; "standalone")] 
    #[test_case("  \"c\"  ", &[LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\"")]; "standalone with space")] 
    #[test_case("\"c\")", &[LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\""), LexemeKind::Name(")")]; "start no space")] 
    #[test_case("  \"c\")", &[LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\""), LexemeKind::Name(")")]; "start preceeding space")] 
    #[test_case("  \"c\" )", &[LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\""), LexemeKind::Name(")")]; "start space around")] 
    #[test_case("(\"c\"", &[LexemeKind::Name("("), LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\"")]; "end no space")]
    #[test_case("(\"c\"  ", &[LexemeKind::Name("("), LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\"")]; "end with preceeding space")]
    #[test_case("( \"c\"  ", &[LexemeKind::Name("("), LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\"")]; "end with space around")]
    #[test_case("(\"c\")", &[LexemeKind::Name("("), LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\""), LexemeKind::Name(")")]; "in between with no space")] 
    #[test_case("( \"c\"  )", &[LexemeKind::Name("("), LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\""), LexemeKind::Name(")")]; "in between with space between")] 
    #[test_case("  (  \"c\" ) ", &[LexemeKind::Name("("), LexemeKind::Name("\""), LexemeKind::Name("c"), LexemeKind::Name("\""), LexemeKind::Name(")")]; "in between with space around")] 
    fn lex_string_with_double_quote_and_curly_brackets(input: &'static str, expected: &[LexemeKind]) {
        println!("---'{input}'---");
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("\'c\'", &[LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'")]; "standalone")] 
    #[test_case("  \'c\'  ", &[LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'")]; "standalone with space")] 
    #[test_case("\'c\'b", &[LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'"), LexemeKind::Name("b")]; "start no space")] 
    #[test_case("  \'c\'b", &[LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'"), LexemeKind::Name("b")]; "start preceeding space")] 
    #[test_case("  \'c\' b", &[LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'"), LexemeKind::Name("b")]; "start space around")] 
    #[test_case("a\'c\'", &[LexemeKind::Name("a"), LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'")]; "end no space")]
    #[test_case("a\'c\'  ", &[LexemeKind::Name("a"), LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'")]; "end with preceeding space")]
    #[test_case("a \'c\'  ", &[LexemeKind::Name("a"), LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'")]; "end with space around")]
    #[test_case("a\'c\'b", &[LexemeKind::Name("a"), LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'"), LexemeKind::Name("b")]; "in between with no space")] 
    #[test_case("a \'c\'  b", &[LexemeKind::Name("a"), LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'"), LexemeKind::Name("b")]; "in between with space between")] 
    #[test_case("  a  \'c\' b ", &[LexemeKind::Name("a"), LexemeKind::Name("\'"), LexemeKind::Name("c"), LexemeKind::Name("\'"), LexemeKind::Name("b")]; "in between with space around")] 
    fn lex_string_with_single_quote_and_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("\"\"", &[LexemeKind::Name("\""), LexemeKind::Name("\"")]; "double_quote")] 
    #[test_case("\'\'", &[LexemeKind::Name("\'"), LexemeKind::Name("\'")]; "single_quote")] 
    fn empty_string(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_matrix(
        ['\u{0022}', '\u{0027}'],
        ["content", "  should\npreserve\n\tspacing  "]
    )]
        //TODO newline and spacing, code, content with " and ', empty string
    fn preserve_string_content(delimiter: char, content: &'static str) {
        let delimiter = delimiter.to_string();
        let input = format!("{delimiter}{content}{delimiter}");
        let lexer = Lexer::from(&input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [LexemeKind::Name(&delimiter), LexemeKind::Name(&content), LexemeKind::Name(&delimiter)];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }
}

