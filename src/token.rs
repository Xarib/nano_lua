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
    line: usize,
    lex_start: usize,
    line_start: usize,
    in_string: bool,
}

impl Lexer<'_> {
    pub fn from(input: &str) -> Lexer {
        Lexer { 
            input,
            chars: input.chars(),
            line: 0, 
            lex_start: 0,
            line_start: 0,
            in_string: false,
        }
    }

}

impl<'a> Lexer<'a>  {
    fn create_lexeme(&self, lex_end: usize) -> Lexeme<'a> {
        // println!("{:?}", self);
        // println!("{:?}", lex_end);
        // println!("{:?}", lex_end - self.lex_start);

        Lexeme {
            kind: LexemeKind::Name(&self.input[self.lex_start..lex_end]),
            line: self.line,
            line_pos: lex_end - self.lex_start,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Lexeme<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.lex_start >= self.input.len() {
            return None;
        }

        let mut lex_end: usize = self.lex_start;
        let mut pos = self.lex_start;

        while let Some(current_char) = self.chars.next() {
            lex_end += 1;
            pos += 1;

            if current_char.is_whitespace() {
                if lex_end - 1 - self.lex_start != 0 {
                    lex_end -= 1;
                    break;
                } else {
                    self.lex_start = pos;
                }
            }
        }

        // No items left && empty
        if lex_end - self.lex_start == 0 {
            return None;
        }

        // Always non empty string
        let lex = self.create_lexeme(lex_end);
        self.lex_start = pos;
        Some(lex)
    }
}

#[derive(PartialEq, Debug)]
pub enum LexemeKind<'a> {
    /// ^[a-zA-Z_][a-zA-Z_0-9]* and not a keyword
    Name(&'a str), // does not begin with a numer, alphanumeric.
    /// Nummerical value,
    Number(& 'a str),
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
        println!("{:?}", expected);
        println!("{:?}", values);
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
        println!("{:?}", expected);
        println!("{:?}", values);
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

}
