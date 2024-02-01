use std::str::Chars;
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
    chars: Chars<'a>,
    lex_start: usize,
    lex_size: usize,
    token_mode: bool,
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
        while let Some(current_char) = self.chars.next() {
            println!("'{}'|'{}'", self.get_val(), current_char);

            if current_char.is_whitespace() {
                self.token_mode = false;

                if self.lex_size != 0 {
                    lex_start_offset = 1;
                    lex_new_init_size = 0;
                    break;
                } else {
                    self.lex_start += 1;
                    continue;
                }
            } else if !self.token_mode && TOKEN_CHAR.contains(&current_char) {
                self.token_mode = true;

                if self.lex_size != 0 {
                    break;
                }
            } else if self.token_mode && !TOKEN_CHAR.contains(&current_char) {
                self.token_mode = false;
                break;
            }

            self.lex_size += 1;
        }

        // No items left && empty
        if self.lex_size == 0 {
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

    fn sequence_equal<T: PartialEq>(a: &[T], b: &[T]) -> bool {
        let matching = a.iter().zip(b.iter()).filter(|&(a, b)| a == b).count();
        matching == a.len() && matching == b.len()
    }

    #[test]
    fn lex_one_char() {
        let input = "w";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [LexemeKind::Name("w")];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_one_word() {
        let input = "word";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [LexemeKind::Name("word")];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_one_word_with_space_around() {
        let input = "  word  ";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [LexemeKind::Name("word")];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_two_chars() {
        let input = "a b";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [
            LexemeKind::Name("a"),
            LexemeKind::Name("b"),
        ];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_two_words() {
        let input = "one two";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [
            LexemeKind::Name("one"),
            LexemeKind::Name("two"),
        ];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_two_words_with_space_around() {
        let input = "  one  two  ";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [
            LexemeKind::Name("one"),
            LexemeKind::Name("two"),
        ];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_singel_token_char() {
        let input = "+";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [
            LexemeKind::Name("+"),
        ];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_token_char_with_no_space() {
        let input = "1+2";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [
            LexemeKind::Name("1"),
            LexemeKind::Name("+"),
            LexemeKind::Name("2"),
        ];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test]
    fn lex_token_char_with_space() {
        let input = "1 + 2";

        let lexer = Lexer::from(input);
        let values = lexer.into_iter().map(|lex| lex.kind).collect::<Vec<_>>();

        let expected = [
            LexemeKind::Name("1"),
            LexemeKind::Name("+"),
            LexemeKind::Name("2"),
        ];
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }
}
