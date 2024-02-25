use lazy_static::lazy_static;
use phf::phf_set;
use regex::Regex;
use std::{fmt::Display, iter::Peekable, str::Chars};
use thiserror::Error;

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

static RESERVED_KEYWORDS: phf::Set<&'static str> = phf_set! {
    "and", "break", "do", "else", "elseif", "end",
    "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return",
    "then", "true", "until", "while"
};

lazy_static! {
    static ref NUMBER_REGEX: Regex = Regex::new(r"^\d(?:[0-9]*(?:\.[0-9]+)?(?:[eE][-+]?[0-9]+)?)|(?:[xX][0-9a-fA-F]*(?:\.[0-9a-fA-F]+)?(?:[pP][-+]?[0-9]+)?)$").unwrap();
    // Allowes "."
    static ref DECIMAL_REGEX: Regex = Regex::new(r"^(?:[0-9]*(?:\.[0-9]*)?(?:[eE][-+]?[0-9]+)?)$").unwrap();
    // Allowes "0x."
    static ref HEX_REGEX: Regex = Regex::new(r"^0[xX][0-9a-fA-F]*(?:\.[0-9a-fA-F]*)?(?:[pP][-+]?[0-9]+)?$").unwrap();
    static ref NAME_REGEX: Regex = Regex::new(r"^[a-zA-Z_][a-zA-Z_0-9]*$").unwrap();
}

#[derive(Error, Debug)]
pub enum LexingError<'a> {
    #[error("'{content}' is not a valid name. At line: {line}, pos: {pos}")]
    InvalidNameFormat {
        content: &'a str,
        line: usize,
        pos: usize,
    },
    #[error("'{content}' is not a valid number. At line: {line}, pos: {pos}")]
    InvalidNumberFormat {
        content: &'a str,
        line: usize,
        pos: usize,
    },
    #[error("{message}. At line: {line}, pos: {pos}")]
    TemporaryInvalidSyntax {
        message: &'static str,
        line: usize,
        pos: usize,
    },
}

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
            line: 1,
            line_start: 0,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Lexeme<'a>, LexingError<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut current_char = match self.chars.next() {
            Some(c) => c,
            None => return None,
        };

        loop {
            while current_char.is_whitespace() {
                if current_char == '\n' {
                    self.line += 1;
                    self.line_start = self.lex_start + 1;
                }

                current_char = match self.chars.next() {
                    Some(c) => {
                        self.lex_start += 1;
                        c
                    }
                    None => return None,
                };
            }

            if current_char != '-' {
                break;
            }

            match self.chars.peek() {
                Some('-') => (),
                _ => return self.process_token(1),
            };

            match self.process_comment(2) {
                // "--"
                Some(c) => current_char = c,
                None => return None,
            };
        }

        // Non whitespace from here

        match current_char {
            '"' => self.process_string('"', 1),
            '\'' => self.process_string('\'', 1),
            '[' => match self.chars.peek() {
                Some('[') | Some('=') => self.process_multiline_string(1),
                _ => self.process_token(1),
            },
            '.' => match self.chars.peek() {
                Some(c) if c.is_digit(10) => self.process_number_like(1),
                Some(_) | None => self.process_token(1),
            }
            current_char if current_char.is_digit(10) => self.process_number_like(1),
            current_char if TOKEN_CHAR.contains(&current_char) => self.process_token(1),
            _ => self.process_word_like(current_char.len_utf8()),
        }
    }
}

impl<'a> Lexer<'a> {
    fn create_lexeme(&mut self, kind: LexemeKind<'a>) -> Lexeme<'a> {
        let lex = Lexeme {
            kind,
            line: self.line,
            line_pos: self.get_pos(),
        };

        self.lex_start += lex.kind.str_len();

        lex
    }

    fn get_pos(&self) -> usize {
        self.lex_start - self.line_start + 1
    }

    fn get_val(&self, lex_size: usize) -> &'a str {
        &self.input[self.lex_start..self.lex_start + lex_size]
    }

    /// Staring from current char
    fn process_word_like(
        &mut self,
        mut size: usize,
    ) -> Option<Result<Lexeme<'a>, LexingError<'a>>> {
        let val = loop {
            match self.chars.peek() {
                Some(next_char) if next_char.is_whitespace() => {
                    break self.get_val(size);
                }
                Some(next_char) if TOKEN_CHAR.contains(next_char) => {
                    break self.get_val(size);
                }
                Some('"') | Some('\'') => {
                    break self.get_val(size);
                }
                Some(_) => {
                    if let Some(c) = self.chars.next() {
                        size += c.len_utf8();
                    }
                }
                None => break self.get_val(size),
            }
        };

        if val.is_empty() {
            None
        } else if RESERVED_KEYWORDS.contains(val) {
            Some(Ok(self.create_lexeme(LexemeKind::Fix(val))))
        } else if NAME_REGEX.is_match(val) {
            Some(Ok(self.create_lexeme(LexemeKind::Name(val))))
        } else {
            Some(Err(LexingError::InvalidNameFormat {
                content: val,
                line: self.line,
                pos: self.get_pos(),
            }))
        }
    }

    /// Staring from current char
    /// Numbers have no space between
    fn process_number_like(
        &mut self,
        mut size: usize,
    ) -> Option<Result<Lexeme<'a>, LexingError<'a>>> {
        let mut exponent_mode = false;
        let val = loop {
            match self.chars.peek() {
                Some('"') | Some('\'') => {
                    break self.get_val(size);
                }
                Some(next_char) if next_char.is_whitespace() => {
                    break self.get_val(size);
                }
                Some('.') => {
                    let c = self.chars.next().expect("peeked");
                    size += c.len_utf8();
                }
                Some('e') | Some('E') | Some('p') | Some('P') => {
                    exponent_mode = true;
                    let c = self.chars.next().expect("peeked");
                    size += c.len_utf8();
                    continue;
                }
                Some('+') | Some('-') if exponent_mode => {
                    // false is set at end of loop
                    let c = self.chars.next().expect("peeked");
                    size += c.len_utf8();
                }
                Some(next_char) if TOKEN_CHAR.contains(next_char) => {
                    break self.get_val(size);
                }
                Some(_) => {
                    if let Some(c) = self.chars.next() {
                        size += c.len_utf8();
                    }
                }
                None => break self.get_val(size),
            }

            exponent_mode = false;
        };

        match val {
            "" => return None,
            "." | "0x." | "0X." => (),
            val if (val.starts_with("0x") || val.starts_with("0X")) && HEX_REGEX.is_match(val) => {
                return Some(Ok(self.create_lexeme(LexemeKind::Number(val))))
            }
            val if DECIMAL_REGEX.is_match(val) => {
                return Some(Ok(self.create_lexeme(LexemeKind::Number(val))))
            }
            _ => (),
        };

        Some(Err(LexingError::InvalidNumberFormat {
            content: val,
            line: self.line,
            pos: self.get_pos(),
        }))
    }

    /// Staring from current char
    fn process_token(&mut self, mut size: usize) -> Option<Result<Lexeme<'a>, LexingError<'a>>> {
        let val = loop {
            match self.chars.peek() {
                Some(next_char) if !TOKEN_CHAR.contains(next_char) => {
                    break self.get_val(size);
                }
                Some('"') | Some('\'') => {
                    break self.get_val(size);
                }
                // No use of get_val because of borrow error.
                Some(_)
                    if !RESERVED_TOKENS
                        .contains(&self.input[self.lex_start..self.lex_start + size + 1]) =>
                {
                    break self.get_val(size);
                }
                Some(_) => {
                    if let Some(c) = self.chars.next() {
                        size += c.len_utf8();
                    }
                }
                None => break self.get_val(size),
            }
        };

        if val.is_empty() {
            None
        } else {
            Some(Ok(self.create_lexeme(LexemeKind::Fix(val))))
        }
    }

    /// Staring from first delimiter
    fn process_string(
        &mut self,
        current_delim: char,
        mut size: usize,
    ) -> Option<Result<Lexeme<'a>, LexingError<'a>>> {
        let val = loop {
            match self.chars.next() {
                Some('\n') => {
                    return Some(Err(LexingError::TemporaryInvalidSyntax {
                        message: "Unexpected newline in simple string",
                        line: self.line,
                        pos: self.get_pos(),
                    }))
                }
                Some('\\') => match self.chars.next() {
                    Some('\n') => {
                        size += 1 + 1; // \ and \n
                        self.line += 1;
                    }
                    Some('z') => {
                        return Some(Err(LexingError::TemporaryInvalidSyntax {
                            message: "'\\z' is not yet supported",
                            line: self.line,
                            pos: self.get_pos(),
                        }))
                    }
                    Some('\r') => match self.chars.peek() {
                        Some('\n') => {
                            self.chars.next().unwrap();
                            size += 1 + 1 + 1; // \ and \r and \n
                            self.line += 1;
                        }
                        _ => size += 1,
                    }
                    Some(c) => size += 1 + c.len_utf8(),
                    None => size += 1,
                },
                Some(c) if c == current_delim => break self.get_val(size + 1),
                Some(c) => {
                    size += c.len_utf8();
                }
                None => {
                    return Some(Err(LexingError::TemporaryInvalidSyntax {
                        message: "String has no ending delimiter",
                        line: self.line,
                        pos: self.get_pos(),
                    }))
                }
            }
        };

        Some(Ok(self.create_lexeme(LexemeKind::StringLiteral(val))))
    }

    /// Staring from first delimiter
    fn process_multiline_string(
        &mut self,
        mut size: usize,
    ) -> Option<Result<Lexeme<'a>, LexingError<'a>>> {
        let mut level = 0;

        loop {
            match self.chars.next() {
                Some('[') => {
                    size += 1;
                    break;
                }
                Some('=') => {
                    size += 1;
                    level += 1;
                }
                _ => {
                    return Some(Err(LexingError::TemporaryInvalidSyntax {
                        message: "Invalid multi line string delimiter",
                        line: self.line,
                        pos: self.get_pos(),
                    }))
                }
            }
        }

        let closing_delim = format!("]{}]", "=".repeat(level));
        let mut from = self.lex_start + closing_delim.len();

        if let Some("]]") = self.input.get(from..from + closing_delim.len()) {
            for _ in 0..level + 2 {
                _ = self.chars.next().expect("error handling");
            }
            return Some(Ok(self.create_lexeme(LexemeKind::StringLiteral(
                self.get_val(size + closing_delim.len()),
            ))));
        }

        loop {
            match self.chars.next() {
                Some('\n') => {
                    self.line += 1;
                    size += 1;
                    from += 1;
                }
                Some(c) => {
                    size += c.len_utf8();
                    from += c.len_utf8();
                }
                None => {
                    return Some(Err(LexingError::TemporaryInvalidSyntax {
                        message: "Unexpected end of multiline string",
                        line: self.line,
                        pos: self.get_pos(),
                    }))
                }
            };
            match self.input.get(from..from + closing_delim.len()) {
                Some(seq) if seq == closing_delim => {
                    for _ in 0..level + 2 {
                        _ = self.chars.next().expect("error handling");
                    }
                    return Some(Ok(self.create_lexeme(LexemeKind::StringLiteral(
                        self.get_val(size + closing_delim.len()),
                    ))));
                }
                None => {
                    return Some(Err(LexingError::TemporaryInvalidSyntax {
                        message: "Unexpected end of multiline string",
                        line: self.line,
                        pos: self.get_pos(),
                    }))
                }
                _ => (),
            };
        }
    }

    fn process_comment(&mut self, mut size: usize) -> Option<char> {
        _ = self.chars.next(); // Skip "-"
        let mut level = 0;

        let next = match self.chars.next() {
            Some(c) => c,
            None => return None,
        };

        size += next.len_utf8();

        match next {
            '[' => {
                loop {
                    match self.chars.next() {
                        Some('[') => {
                            size += 1;
                            break;
                        }
                        Some('=') => {
                            size += 1;
                            level += 1;
                        }
                        Some('\n') => {
                            self.line += 1;
                            self.lex_start += size + 1;
                            self.line_start = self.lex_start;
                            return self.chars.next();
                        }
                        Some(c) => {
                            size += c.len_utf8();
                            return self.process_single_line_comment(size);
                        }
                        None => return None,
                    };
                }
                self.process_multi_line_comment(size, level)
            }
            '\n' => {
                self.line += 1;
                self.lex_start += size;
                self.line_start = self.lex_start;
                self.chars.next()
            }
            _ => self.process_single_line_comment(size),
        }
    }

    fn process_single_line_comment(&mut self, mut size: usize) -> Option<char> {
        loop {
            let next = match self.chars.next() {
                Some(c) => {
                    size += c.len_utf8();
                    c
                }
                None => break,
            };

            if next == '\n' {
                self.line += 1;
                break;
            }
        }

        self.lex_start += size;
        self.line_start = self.lex_start;
        self.chars.next()
    }

    fn process_multi_line_comment(&mut self, mut size: usize, level: usize) -> Option<char> {
        let closing_delim = format!("]{}]", "=".repeat(level));
        let delim_len = closing_delim.len();
        let mut from = self.lex_start + closing_delim.len();

        loop {
            match self.input.get(from..from + delim_len) {
                Some(seq) if seq == closing_delim => {
                    for _ in 0..level {
                        _ = self.chars.next().expect("error handling");
                    }

                    self.lex_start += size + level;
                    return self.chars.next();
                }
                None => return None,
                _ => (),
            };
            match self.chars.next() {
                Some('\n') => {
                    self.line += 1;
                    size += 1;
                    from += 1;
                }
                Some(c) => {
                    size += c.len_utf8();
                    from += c.len_utf8();
                }
                None => return None,
            };
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum LexemeKind<'a> {
    /// ^[a-zA-Z_][a-zA-Z_0-9]* and not a keyword
    Name(&'a str),
    /// Nummerical value,
    Number(&'a str),
    /// Primarly to preserve spacing and lines.
    /// Includes string delimiters.
    /// Split this when gen fn are available.
    StringLiteral(&'a str),
    /// Anything thath is a fixed char or string sequence in the grammar. nil | false | + | ... | end | and co.
    /// Takes the biggest variant possible
    Fix(&'a str),
}

impl LexemeKind<'_> {
    fn str_len(&self) -> usize {
        match self {
            LexemeKind::Name(s) => s.len(),
            LexemeKind::Number(s) => s.len(),
            LexemeKind::StringLiteral(s) => s.len(),
            LexemeKind::Fix(s) => s.len(),
        }
    }
}

impl Display for LexemeKind<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LexemeKind::Name(_) => write!(f, "Name"),
            LexemeKind::Number(_) => write!(f, "Number"),
            LexemeKind::StringLiteral(_) => write!(f, "String Literal"),
            LexemeKind::Fix(s) => write!(f, "{}", s),
        }
    }
}

#[derive(Debug)]
pub struct Lexeme<'a> {
    pub kind: LexemeKind<'a>,
    pub line: usize,
    pub line_pos: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::{test_case, test_matrix};

    // TODO test errors

    fn sequence_equal<T: PartialEq>(a: &[T], b: &[T]) -> bool {
        if a.len() != b.len() {
            return false;
        }

        a.iter().zip(b.iter()).all(|(a, b)| a == b)
    }

    #[test_case("w", &[LexemeKind::Name("w")]; "single char")]
    #[test_case("  w  ", &[LexemeKind::Name("w")]; "single char space around")]
    #[test_case("word", &[LexemeKind::Name("word")]; "single word")]
    #[test_case("  word  ", &[LexemeKind::Name("word")]; "single word space around")]
    fn lex_single_word(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("123", &[LexemeKind::Number("123")]; "integer")]
    #[test_case("123e1", &[LexemeKind::Number("123e1")]; "integer with exponent")]
    #[test_case("123e+2", &[LexemeKind::Number("123e+2")]; "integer with explicit positive exponent")]
    #[test_case("123E-1", &[LexemeKind::Number("123E-1")]; "integer with negative exponent")]
    #[test_case("0xff", &[LexemeKind::Number("0xff")]; "integer hex")]
    #[test_case("0XBEBADA", &[LexemeKind::Number("0XBEBADA")]; "intger hex capitalized")]
    #[test_case("0xffP4", &[LexemeKind::Number("0xffP4")]; "intger hex exponent")]
    #[test_case("0xffP+4", &[LexemeKind::Number("0xffP+4")]; "intger hex explicit positive exponent")]
    #[test_case("0xffp-4", &[LexemeKind::Number("0xffp-4")]; "intger hex negative exponent")]
    #[test_case("3.14159", &[LexemeKind::Number("3.14159")]; "floating point")]
    #[test_case("1.", &[LexemeKind::Number("1.")]; "floating point dot last")]
    #[test_case(".1", &[LexemeKind::Number(".1")]; "floating point dot first")]
    #[test_case("0xf.", &[LexemeKind::Number("0xf.")]; "floating point dot last hex")]
    #[test_case("0x.f", &[LexemeKind::Number("0x.f")]; "floating point dot first hex")]
    #[test_case("3.1e1", &[LexemeKind::Number("3.1e1")]; "floating point with exponent")]
    #[test_case("3.1e+2", &[LexemeKind::Number("3.1e+2")]; "floating point with explicit positive exponent")]
    #[test_case("3.1E-1", &[LexemeKind::Number("3.1E-1")]; "floating point with negative exponent")]
    #[test_case("0xb.c", &[LexemeKind::Number("0xb.c")]; "floating point hex")]
    #[test_case("0XA.F", &[LexemeKind::Number("0XA.F")]; "floating point hex capitalized")]
    #[test_case("0x1.fP10", &[LexemeKind::Number("0x1.fP10")]; "floating point hex with exponent")]
    #[test_case("0x1.fP+10", &[LexemeKind::Number("0x1.fP+10")]; "floating point hex with explicit positive exponent")]
    #[test_case("0x1.fp-10", &[LexemeKind::Number("0x1.fp-10")]; "floating point hex with nexative exponent")]
    fn lex_single_number(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        println!("{:?}", expected);
        println!("{:?}", values);
        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("a b", &[LexemeKind::Name("a"), LexemeKind::Name("b")]; "char")]
    #[test_case("  a b  ", &[LexemeKind::Name("a"), LexemeKind::Name("b")]; "char space around")]
    #[test_case("one two", &[LexemeKind::Name("one"), LexemeKind::Name("two")]; "words")]
    #[test_case("  one   two  ", &[LexemeKind::Name("one"), LexemeKind::Name("two")]; "words space around")]
    fn lex_multi_word(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("+", &[LexemeKind::Fix("+")]; "standalone")]
    #[test_case("  +  ", &[LexemeKind::Fix("+")]; "standalone with space")]
    #[test_case("+2", &[LexemeKind::Fix("+"), LexemeKind::Number("2")]; "start no space")]
    #[test_case("  +2", &[LexemeKind::Fix("+"), LexemeKind::Number("2")]; "start with preceeding space")]
    #[test_case("  + 2", &[LexemeKind::Fix("+"), LexemeKind::Number("2")]; "start with space around")]
    #[test_case("1+", &[LexemeKind::Number("1"), LexemeKind::Fix("+")]; "end no space")]
    #[test_case("1+  ", &[LexemeKind::Number("1"), LexemeKind::Fix("+")]; "end with preceeding space")]
    #[test_case("1 +  ", &[LexemeKind::Number("1"), LexemeKind::Fix("+")]; "end with space around")]
    #[test_case("1+2", &[LexemeKind::Number("1"), LexemeKind::Fix("+"), LexemeKind::Number("2")]; "in between with no space")]
    #[test_case("1 + 2", &[LexemeKind::Number("1"), LexemeKind::Fix("+"), LexemeKind::Number("2")]; "in between with space between")]
    #[test_case("  1   +  2  ", &[LexemeKind::Number("1"), LexemeKind::Fix("+"), LexemeKind::Number("2")]; "in between with space around")]
    fn lex_token_1_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("==", &[LexemeKind::Fix("==")]; "standalone")]
    #[test_case("  ==  ", &[LexemeKind::Fix("==")]; "standalone with space")]
    #[test_case("==2", &[LexemeKind::Fix("=="), LexemeKind::Number("2")]; "start no space")]
    #[test_case("  ==2", &[LexemeKind::Fix("=="), LexemeKind::Number("2")]; "start with preceeding space")]
    #[test_case("  == 2", &[LexemeKind::Fix("=="), LexemeKind::Number("2")]; "start with space around")]
    #[test_case("1==", &[LexemeKind::Number("1"), LexemeKind::Fix("==")]; "end no space")]
    #[test_case("1==  ", &[LexemeKind::Number("1"), LexemeKind::Fix("==")]; "end with preceeding space")]
    #[test_case("1 ==  ", &[LexemeKind::Number("1"), LexemeKind::Fix("==")]; "end with space around")]
    #[test_case("1==2", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Number("2")]; "in between with no space")]
    #[test_case("1 == 2", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Number("2")]; "in between with space between")]
    #[test_case("  1   ==  2  ", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Number("2")]; "in between with space around")]
    fn lex_token_2_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("...", &[LexemeKind::Fix("...")]; "standalone")]
    #[test_case("  ...  ", &[LexemeKind::Fix("...")]; "standalone with space")]
    #[test_case("...b", &[LexemeKind::Fix("..."), LexemeKind::Name("b")]; "start no space")]
    #[test_case("  ...b", &[LexemeKind::Fix("..."), LexemeKind::Name("b")]; "start with preceeding space")]
    #[test_case("  ... b", &[LexemeKind::Fix("..."), LexemeKind::Name("b")]; "start with space around")]
    #[test_case("a...", &[LexemeKind::Name("a"), LexemeKind::Fix("...")]; "end no space")]
    #[test_case("a...  ", &[LexemeKind::Name("a"), LexemeKind::Fix("...")]; "end with preceeding space")]
    #[test_case("a ...  ", &[LexemeKind::Name("a"), LexemeKind::Fix("...")]; "end with space around")]
    #[test_case("a...b", &[LexemeKind::Name("a"), LexemeKind::Fix("..."), LexemeKind::Name("b")]; "in between with no space")]
    #[test_case("a ... b", &[LexemeKind::Name("a"), LexemeKind::Fix("..."), LexemeKind::Name("b")]; "in between with space between")]
    #[test_case("  a   ...  b  ", &[LexemeKind::Name("a"), LexemeKind::Fix("..."), LexemeKind::Name("b")]; "in between with space around")]
    fn lex_token_3_chars(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("===", &[LexemeKind::Fix("=="), LexemeKind::Fix("=")]; "standalone")]
    #[test_case("  ===  ", &[LexemeKind::Fix("=="), LexemeKind::Fix("=")]; "standalone with space")]
    #[test_case("===2", &[LexemeKind::Fix("=="), LexemeKind::Fix("="), LexemeKind::Number("2")]; "start no space")]
    #[test_case("  ===2", &[LexemeKind::Fix("=="), LexemeKind::Fix("="), LexemeKind::Number("2")]; "start with preceeding space")]
    #[test_case("  === 2", &[LexemeKind::Fix("=="), LexemeKind::Fix("="), LexemeKind::Number("2")]; "start with space around")]
    #[test_case("1===", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Fix("=")]; "end no space")]
    #[test_case("1===  ", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Fix("=")]; "end with preceeding space")]
    #[test_case("1 ===  ", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Fix("=")]; "end with space around")]
    #[test_case("1===2", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Fix("="), LexemeKind::Number("2")]; "in between with no space")]
    #[test_case("1 === 2", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Fix("="), LexemeKind::Number("2")]; "in between with space between")]
    #[test_case("  1   ===  2  ", &[LexemeKind::Number("1"), LexemeKind::Fix("=="), LexemeKind::Fix("="), LexemeKind::Number("2")]; "in between with space around")]
    fn lex_always_biggest_possible(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("\"content\"", &[LexemeKind::StringLiteral("\"content\"")]; "standalone")]
    #[test_case("  \"content\"  ", &[LexemeKind::StringLiteral("\"content\"")]; "standalone with space")]
    #[test_case("\"content\"b", &[LexemeKind::StringLiteral("\"content\""), LexemeKind::Name("b")]; "start no space")]
    #[test_case("  \"content\"b", &[LexemeKind::StringLiteral("\"content\""), LexemeKind::Name("b")]; "start with preceeding space")]
    #[test_case("  \"content\" b", &[LexemeKind::StringLiteral("\"content\""), LexemeKind::Name("b")]; "start with space around")]
    #[test_case("a\"content\"", &[LexemeKind::Name("a"), LexemeKind::StringLiteral("\"content\"")]; "end no space")]
    #[test_case("a\"content\"  ", &[LexemeKind::Name("a"), LexemeKind::StringLiteral("\"content\"")]; "end with preceeding space")]
    #[test_case("a \"content\"  ", &[LexemeKind::Name("a"), LexemeKind::StringLiteral("\"content\"")]; "end with space around")]
    #[test_case("a\"content\"b", &[LexemeKind::Name("a"), LexemeKind::StringLiteral("\"content\""), LexemeKind::Name("b")]; "in between with no space")]
    #[test_case("a \"content\" b", &[LexemeKind::Name("a"), LexemeKind::StringLiteral("\"content\""), LexemeKind::Name("b")]; "in between with space between")]
    #[test_case("  a   \"content\"  b  ", &[LexemeKind::Name("a"), LexemeKind::StringLiteral("\"content\""), LexemeKind::Name("b")]; "in between with space around")]
    fn lex_string_with_double_quote_around_letters(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("''", &[LexemeKind::StringLiteral("''")]; "standalone")]
    #[test_case("  ''  ", &[LexemeKind::StringLiteral("''")]; "standalone with space")]
    #[test_case("'')", &[LexemeKind::StringLiteral("''"), LexemeKind::Fix(")")]; "start no space")]
    #[test_case("  '')", &[LexemeKind::StringLiteral("''"), LexemeKind::Fix(")")]; "start with preceeding space")]
    #[test_case("  '' )", &[LexemeKind::StringLiteral("''"), LexemeKind::Fix(")")]; "start with space around")]
    #[test_case("(''", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("''")]; "end no space")]
    #[test_case("(''  ", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("''")]; "end with preceeding space")]
    #[test_case("( ''  ", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("''")]; "end with space around")]
    #[test_case("('')", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("''"), LexemeKind::Fix(")")]; "in between with no space")]
    #[test_case("( '' )", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("''"), LexemeKind::Fix(")")]; "in between with space between")]
    #[test_case("  (   ''  )  ", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("''"), LexemeKind::Fix(")")]; "in between with space around")]
    fn lex_empty_string_using_singel_quote_and_brackets_around_token(
        input: &'static str,
        expected: &[LexemeKind],
    ) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("[[]]", &[LexemeKind::StringLiteral("[[]]")]; "standalone")]
    #[test_case("  [[]]  ", &[LexemeKind::StringLiteral("[[]]")]; "standalone with space")]
    #[test_case("[[]])", &[LexemeKind::StringLiteral("[[]]"), LexemeKind::Fix(")")]; "start no space")]
    #[test_case("  [[]])", &[LexemeKind::StringLiteral("[[]]"), LexemeKind::Fix(")")]; "start with preceeding space")]
    #[test_case("  [[]] )", &[LexemeKind::StringLiteral("[[]]"), LexemeKind::Fix(")")]; "start with space around")]
    #[test_case("([[]]", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("[[]]")]; "end no space")]
    #[test_case("([[]]  ", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("[[]]")]; "end with preceeding space")]
    #[test_case("( [[]]  ", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("[[]]")]; "end with space around")]
    #[test_case("([[]])", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("[[]]"), LexemeKind::Fix(")")]; "in between with no space")]
    #[test_case("( [[]] )", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("[[]]"), LexemeKind::Fix(")")]; "in between with space between")]
    #[test_case("  (   [[]]  )  ", &[LexemeKind::Fix("("), LexemeKind::StringLiteral("[[]]"), LexemeKind::Fix(")")]; "in between with space around")]
    fn lex_empty_string_using_sq_brackets_and_brackets_around_token(
        input: &'static str,
        expected: &[LexemeKind],
    ) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_matrix(
        ["\u{0022}", "\u{0027}"],
        ["content", "ä", "ℝ", "😂", "  should\\npreserve\\n\tspacing  ", "if true then\\n    print(1)\\nelse\\n    print(0)\\nend"]
    )]
    fn lex_string_preserve_content(delimiter: &'static str, content: &'static str) {
        let input = format!("{delimiter}{content}{delimiter}");
        let expected = [LexemeKind::StringLiteral(&input)];

        let lexer = Lexer::from(&input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_matrix(
        [0, 2],
        ["content", "ä", "ℝ", "😂", "  should\\npreserve\\n\tspacing  ", "if true then\\n    print(1)\\nelse\\n    print(0)\\nend"]
    )]
    fn lex_multiline_string_preserve_content(level: usize, content: &'static str) {
        let level_str = "=".repeat(level);
        let input = format!("[{level_str}[{content}]{level_str}]");
        let expected = [LexemeKind::StringLiteral(&input)];

        let lexer = Lexer::from(&input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("\' \", \\\", \\' \'", &[LexemeKind::StringLiteral("\' \", \\\", \\' \'")]; "single quote")]
    #[test_case("\" ', \\', \\\" \"", &[LexemeKind::StringLiteral("\" ', \\', \\\" \"")]; "double quote")]
    #[test_case("'\\f'", &[LexemeKind::StringLiteral("'\\f'")]; "escape other chars")]
    #[test_case("'foo\\\nbar'", &[LexemeKind::StringLiteral("'foo\\\nbar'")]; "escape newline")]
    #[test_case("'foo\\\r\nbar'", &[LexemeKind::StringLiteral("'foo\\\r\nbar'")]; "escape newline with carriage return")]
    fn lex_string_preserve_escapeings(input: &'static str, expected: &[LexemeKind]) {
        println!("{}", input);
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("and", &[LexemeKind::Fix("and")]; "keyword 'and'")]
    #[test_case("function", &[LexemeKind::Fix("function")]; "keyword 'function'")]
    fn keyword_is_lexeme_kind_fix(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("=😂", &[LexemeKind::Fix("="), LexemeKind::Name("😂")]; "escape other chars")]
    #[ignore = "todo implementation expect error"]
    fn lex_edge_case(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("--\n1", &[LexemeKind::Number("1")]; "one line empty")]
    #[test_case("--   \n   1", &[LexemeKind::Number("1")]; "one line empty with space")]
    #[test_case("-- comment\n1", &[LexemeKind::Number("1")]; "one line")]
    #[test_case("--[ a\n1", &[LexemeKind::Number("1")]; "one line edge case 1")]
    #[test_case("--[ [\n1", &[LexemeKind::Number("1")]; "one line edge case 2")]
    #[test_case("--[= [\n1", &[LexemeKind::Number("1")]; "one line edge case 3")]
    #[test_case("--[ =[\n1", &[LexemeKind::Number("1")]; "one line edge case 4")]
    #[test_case("--[\n1", &[LexemeKind::Number("1")]; "one line edge case 5")]
    #[test_case("--[=\n1", &[LexemeKind::Number("1")]; "one line edge case 6")]
    #[test_case("--[[]]\n1", &[LexemeKind::Number("1")]; "multi line on a slingle line")]
    #[test_case("--[[\nasdf\n\nasdf]]\n1", &[LexemeKind::Number("1")]; "multi line on multiple line")]
    #[test_case("--[=[\nasdf]]\n\nasdf]=]\n1", &[LexemeKind::Number("1")]; "multi line with equal")]
    fn skip_comments_with_content_after(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("1--", &[LexemeKind::Number("1")]; "one line empty")]
    #[test_case("1--   \n", &[LexemeKind::Number("1")]; "one line empty with space")]
    #[test_case("1-- comment", &[LexemeKind::Number("1")]; "one line")]
    #[test_case("1--[ a", &[LexemeKind::Number("1")]; "one line edge case 1")]
    #[test_case("1--[ [", &[LexemeKind::Number("1")]; "one line edge case 2")]
    #[test_case("1--[= [", &[LexemeKind::Number("1")]; "one line edge case 3")]
    #[test_case("1--[ =[", &[LexemeKind::Number("1")]; "one line edge case 4")]
    #[test_case("1--[", &[LexemeKind::Number("1")]; "one line edge case 5")]
    #[test_case("1--[=", &[LexemeKind::Number("1")]; "one line edge case 6")]
    #[test_case("1--[[]]", &[LexemeKind::Number("1")]; "multi line on a slingle line")]
    #[test_case("1--[[\nasdf\n\nasdf]]", &[LexemeKind::Number("1")]; "multi line on multiple line")]
    #[test_case("1--[=[\nasdf]]\n\nasdf]=]", &[LexemeKind::Number("1")]; "multi line with equal")]
    fn skip_comments_with_no_content_after(input: &'static str, expected: &[LexemeKind]) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").kind)
            .collect::<Vec<_>>();

        assert_eq!(expected.len(), values.len());
        assert!(sequence_equal(&expected, &values));
    }

    #[test_case("1", 1; "1 no newline")]
    #[test_case("   4", 4; "4 no newline")]
    #[test_case(" \n\n1", 1; "1 with new lines")]
    #[test_case("\n\n   4", 4; "4 with new lines")]
    #[test_case(" \n    \n   4", 4; "4 with new lines with space")]
    #[test_case("--\n 2", 2; "single line comment empty")]
    #[test_case("--c\n 2", 2; "single line comment")]
    #[test_case("--[\n 2", 2; "single line comment edge case")]
    #[test_case("--[[]]\n  3", 3; "multiline line comment")]
    #[test_case("--[[]]7", 7; "multiline line comment no newline")]
    fn assign_correct_line_pos(input: &'static str, pos: usize) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").line_pos)
            .collect::<Vec<_>>();

        assert_eq!(1, values.len());
        assert_eq!(pos, values[0]);
    }

    #[test_case("1", 1; "1 no newline")]
    #[test_case(" 1\n 2\n3", 3; "2 new lines")]
    #[test_case("'1\\n 1 \\n' \n 2", 2; "do not count escaped newlines in string")]
    #[test_case("[[1 \n2 \\n 2]] \n 3", 3; "do count newlines but not escaped newlines in multiline string")]
    #[test_case("1 --\n 2", 2; "single line comment empty")]
    #[test_case("1 --c\n 2", 2; "single line comment")]
    #[test_case("1 --[\n 2", 2; "single line comment edge case")]
    #[test_case("1 --[[\n2\n3]] 3", 3; "multiline line comment")]
    #[test_case("'1\\\n2'", 2; "escape newline")]
    #[test_case("'1\\\r\n2'", 2; "escape newline with carriage return")]
    fn assign_correct_line(input: &'static str, pos: usize) {
        let lexer = Lexer::from(input);
        let values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").line)
            .collect::<Vec<_>>();

        assert_eq!(pos, *values.last().unwrap());
    }

    #[test]
    #[should_panic]
    fn disallow_newline_in_one_line_string() {
        let lexer = Lexer::from("'\n'");
        let _values = lexer
            .into_iter()
            .map(|lex| lex.expect("no error").line)
            .collect::<Vec<_>>();
    }
}
