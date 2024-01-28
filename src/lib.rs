use std::{
    collections::{HashMap, HashSet},
    str::Chars,
    usize,
};

use ordered_float::NotNan;
use phf::phf_set;

#[derive(Debug, PartialEq, Eq, Hash)]
enum HashTypes {
    Boolean(bool),
    /// None = Nan and Some = non NaN value.
    Number(Option<NotNan<f64>>),
    String(String),
}

#[derive(Debug, PartialEq, Eq)]
enum Type {
    Boolean(bool),
    Number(NotNan<f64>),
    String(String),
    HashTable(HashMap<HashTypes, Type>),
    // Test if reference of Type is a better index.
    // Look into BTreeMap
    //IndexTable(Vec<Type>), TODO special case. Could be used for more perf
    // TODO Function
}

// TODO support nan
type LuaType = Option<Type>;

static RESERVED_TOKENS: phf::Set<&'static str> = phf_set! {
    "+", "-", "*", "/", "%", "^", "#",
    "&", "~", "|", "<<", ">>", "//",
    "==", "~=", "<=", ">=", "<", ">", "=",
    "(", ")", "{", "}", "[", "]", "::",
    ";", ":", ",", ".", "..", "..."
};

static TOKEN_CHAR: phf::Set<&'static str> = phf_set! {
    "+", "-", "*", "/", "%", "^", "#",
    "&", "~", "|", "<", ">", "=",
    "(", ")", "{", "}", "[", "]",
    ";", ":", ",", ".",
};

static RESERVED_KEYWORDS: phf::Set<&'static str> = phf_set! {
    "and", "break", "do", "else", "elseif", "end",
    "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return",
    "then", "true", "until", "while"
};

#[derive(Debug)]
struct Token<'input> {
    value: &'input str,
    line: usize,
    pos: usize,
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::<Token>::new();

    let mut line: usize = 1;
    let mut line_pos: usize = 1;

    let mut token_start: usize = 0;
    let mut input_pos: usize = 0;

    let mut is_token: bool = false;
    while input_pos < input.len() {
        let current_char = &input[input_pos..input_pos + 1];
        println!("'{}'", current_char);

        if current_char == " " {
            if token_start < input_pos {
                tokens.push(Token {
                    value: &input[token_start..input_pos],
                    line,
                    pos: line_pos,
                });
            }

            token_start = input_pos + 1;
        } else if !is_token && TOKEN_CHAR.contains(current_char) {
            if token_start < input_pos {
                tokens.push(Token {
                    value: &input[token_start..input_pos],
                    line,
                    pos: line_pos,
                });
            }

            token_start = input_pos;
            is_token = true;
        } else if is_token && !TOKEN_CHAR.contains(current_char) {
            if token_start < input_pos {
                tokens.push(Token {
                    value: &input[token_start..input_pos],
                    line,
                    pos: line_pos,
                });
            }
            token_start = input_pos;

            is_token = false;
        }

        input_pos += 1;
    }

    // EOL

    if token_start < input_pos {
        tokens.push(Token {
            value: &input[token_start..input_pos],
            line,
            pos: line_pos,
        });
    }

    println!("{:?}", tokens);

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequence_equal<T: PartialEq>(a: &[T], b: &[T]) -> bool {
        let matching = a.iter().zip(b.iter()).filter(|&(a, b)| a == b).count();
        matching == a.len() && matching == b.len()
    }

    #[test]
    fn tokenize_one_word() {
        let input = "word";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["word"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_one_word_with_space_around() {
        let input = "  word  ";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["word"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_two_words() {
        let input = "one two";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["one", "two"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_two_words_with_space_around() {
        let input = "  one two  ";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["one", "two"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens() {
        let input = "1 + 2";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["1", "+", "2"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_no_space() {
        let input = "1+2";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["1", "+", "2"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_only() {
        let input = "+++";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["+++"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_longer_than_one() {
        let input = "a==b";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["a", "==", "b"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_longer_than_one_at_end() {
        let input = "a==";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["a", "=="];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_brackets() {
        let input = "[a]";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["[", "a", "]"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }
}
