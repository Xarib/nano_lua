use phf::phf_set;

static TOKEN_CHAR: phf::Set<&'static str> = phf_set! {
    "+", "-", "*", "/", "%", "^", "#",
    "&", "~", "|", "<", ">", "=",
    "(", ")", "{", "}", "[", "]",
    ";", ":", ",", ".",
};

#[derive(Debug)]
pub struct Token<'input> {
    value: &'input str,
    line: usize,
    pos: usize,
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::<Token>::new();

    let mut line: usize = 1;

    let mut token_start: usize = 0;
    let mut line_start: usize = 0;
    let mut input_pos: usize = 0;

    let mut is_token: bool = false;
    while input_pos < input.len() {
        let current_char = &input[input_pos..input_pos + 1];

        if current_char.chars().next().unwrap().is_whitespace() {
            if token_start < input_pos {
                tokens.push(Token {
                    value: &input[token_start..input_pos],
                    line,
                    pos: token_start - line_start + 1,
                });
            }

            token_start = input_pos + 1;
        } else if !is_token && TOKEN_CHAR.contains(current_char) {
            if token_start < input_pos {
                tokens.push(Token {
                    value: &input[token_start..input_pos],
                    line,
                    pos: token_start - line_start + 1,
                });
            }

            token_start = input_pos;
            is_token = true;
        } else if is_token && !TOKEN_CHAR.contains(current_char) {
            if token_start < input_pos {
                tokens.push(Token {
                    value: &input[token_start..input_pos],
                    line,
                    pos: token_start - line_start + 1,
                });
            }

            token_start = input_pos;
            is_token = false;
        }

        if current_char == "\n" {
            line += 1;
            line_start = input_pos + 1;
        }

        input_pos += 1;
    }

    // EOF

    if token_start < input_pos {
        tokens.push(Token {
            value: &input[token_start..input_pos],
            line,
            pos: token_start - line_start + 1,
        });
    }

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
    fn tokenize_reserved_token_char() {
        let input = "1 + 2";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["1", "+", "2"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_char_no_space() {
        let input = "1+2";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["1", "+", "2"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_tokens_chars_only() {
        let input = "+++";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["+++"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_token_chars_longer_than_one() {
        let input = "a==b";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["a", "==", "b"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_token_chars_longer_than_one_at_end() {
        let input = "a==";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["a", "=="];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_token_chars_longer_than_one_at_start() {
        let input = "==b";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["==", "b"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_token_chars_brackets() {
        let input = "[a]";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["[", "a", "]"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn tokenize_reserved_token_brackets() {
        let input = "[a]";

        let tokens = tokenize(input);
        let token_str = tokens.iter().map(|t| t.value).collect::<Vec<_>>();

        let expected = ["[", "a", "]"];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_str));
    }

    #[test]
    fn store_correct_line() {
        let input = "

            line_three

            line_five";

        let tokens = tokenize(input);
        let token_lines = tokens.iter().map(|t| t.line).collect::<Vec<_>>();

        let expected = [3, 5];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_lines));
    }

    #[test]
    fn store_correct_line_pos() {
        let input = "
  pos_3 pos_9

   pos_4*pos_10
    ";

        let tokens = tokenize(input);
        let token_lines = tokens.iter().map(|t| t.pos).collect::<Vec<_>>();

        let expected = [3, 9, 4, 9, 10];
        assert_eq!(expected.len(), tokens.len());
        assert!(sequence_equal(&expected, &token_lines));
    }
}
