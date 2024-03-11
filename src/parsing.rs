use std::iter::Peekable;

use crate::lexing::{Lexeme, LexemeKind, LexingError};

pub struct NopVisitor;

impl NopVisitor {
    pub fn new() -> Self {
        Self {}
    }
}

impl ParserVisitor<'_> for NopVisitor {}

#[derive(thiserror::Error, Debug)]
pub enum Error<'a> {
    #[error("{0}")]
    LexingError(LexingError<'a>),
    #[error("{0}")]
    ParsingError(ParsingError<'a>),
    // TODO runtime
}

impl<'a> From<LexingError<'a>> for Error<'a> {
    fn from(e: LexingError<'a>) -> Self {
        Error::LexingError(e)
    }
}

impl<'a> From<ParsingError<'a>> for Error<'a> {
    fn from(e: ParsingError<'a>) -> Self {
        Error::ParsingError(e)
    }
}

impl<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>>> From<I> for Error<'a> {
    fn from(mut lexer: I) -> Self {
        Error::from(lexer.next().unwrap().unwrap_err())
    }
}

// TODO get correct positions.
#[derive(thiserror::Error, Debug)]
pub enum ParsingError<'a> {
    #[error("Unexpected end of input. Expected lexeme")]
    EndOfInput,
    #[error("{message}")]
    UnexpectedLexeme { message: String, found: Lexeme<'a> },
    #[error("{message}")]
    AssignToFunction { message: String },
    #[error("{message}")]
    FunctionNoArgs { message: String },
}

fn err_msg_location(lexeme: &Lexeme) -> String {
    format!("At line: {}", lexeme.line)
}

fn err_msg_expected<const N: usize>(expected: [LexemeKind; N]) -> String {
    format!("[{}]", expected.map(|lex| lex.to_string()).join(" or "))
}

/// Essentially a collection of callback functions
/// Default implementation must be always NOP or drop arguments
pub trait ParserVisitor<'a> {
    fn on_lexeme(&mut self, lexeme: Lexeme<'a>) { drop(lexeme) }

    fn on_block_enter(&mut self) {}
    fn on_block_leave(&mut self) {}

    fn on_stat_assignment_or_functioncall_enter(&mut self) {}
    fn on_stat_assignment_leave(&mut self) {}
    fn on_stat_functioncall_leave(&mut self) {}

    fn on_stat_goto_enter(&mut self) {}
    fn on_stat_goto_leave(&mut self) {}

    fn on_stat_do_enter(&mut self) {}
    fn on_stat_do_leave(&mut self) {}

    fn on_stat_while_enter(&mut self) {}
    fn on_stat_while_leave(&mut self) {}

    fn on_stat_repeat_enter(&mut self) {}
    fn on_stat_repeat_leave(&mut self) {}

    fn on_stat_if_enter(&mut self) {}
    fn on_stat_if_leave(&mut self) {}

    fn on_stat_for_numeric_enter(&mut self) {}
    fn on_stat_for_numeric_leave(&mut self) {}

    fn on_stat_for_generic_enter(&mut self) {}
    fn on_stat_for_generic_leave(&mut self) {}

    fn on_stat_function_enter(&mut self) {}
    fn on_stat_function_leave(&mut self) {}

    fn on_stat_local_function_enter(&mut self) {}
    fn on_stat_local_function_leave(&mut self) {}

    fn on_stat_local_assignment_enter(&mut self) {}
    fn on_stat_local_assignment_leave(&mut self) {}

    fn on_exp_enter(&mut self) {}
    fn on_exp_leave(&mut self) {}
}

// README
// #1
// Parse exactly what the syntax says even if it does not make sense.
// Grammar reference https://www.lua.org/manual/5.4/manual.html#9
// Example: "break" statement not in a loop. Is accepted by the syntax but should cause a runtime
// error. Runtime is not handled in this file.
//
// #2
// In a function only consume whats is fix in the production.
// Example: stat ::= if exp then block {elseif exp then block} [else block] end
// Stat only consumes: if, then, {elseif, then}, [else], end,
// exp and block are other functions

fn next_with_no_check<'a, I>(lexer: &mut Peekable<I>, visitor: &mut impl ParserVisitor<'a>) -> Result<(), Error<'a>>
where
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>>,
{
    match lexer.next() {
        Some(Ok(next)) => {
            visitor.on_lexeme(next);
            Ok(())
        },
        Some(Err(e)) => Err(Error::from(e)),
        None => unreachable!(),
    }
}

fn next_with_exact_check<'a, I>(
    lexer: &mut Peekable<I>,
    expected: LexemeKind<'a>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>>
where
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>>,
{
    match lexer.next() {
        Some(Ok(next)) if next.kind == expected => {
            visitor.on_lexeme(next);
            Ok(())
        },
        Some(Ok(next)) => Err(Error::from(ParsingError::UnexpectedLexeme {
            message: format!(
                "Invalid input. Expected {}. {}",
                err_msg_expected([expected]),
                err_msg_location(&next)
            ),
            found: next,
        })),
        None => Err(Error::from(ParsingError::EndOfInput)),
        Some(Err(e)) => Err(Error::from(e)),
    }
}

fn next_with_discriminant_check<'a, I>(
    lexer: &mut Peekable<I>,
    expected: LexemeKind<'a>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>>
where
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>>,
{
    match lexer.next() {
        Some(Ok(next)) if discriminant_eqal(&next.kind, &expected) => {
            visitor.on_lexeme(next);
            Ok(())
        },
        Some(Ok(next)) => Err(Error::from(ParsingError::UnexpectedLexeme {
            message: format!(
                "Invalid input. Expected {}. {}",
                err_msg_expected([expected]),
                err_msg_location(&next)
            ),
            found: next,
        })),
        None => Err(Error::from(ParsingError::EndOfInput)),
        Some(Err(e)) => Err(Error::from(e)),
    }
}

fn discriminant_eqal(a: &LexemeKind, b: &LexemeKind) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

pub fn parse_top_block<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    visitor.on_block_enter();
    loop {
        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix("return") => {
                break parse_retstat(lexer, visitor, |_| false)?;
            }
            Some(Ok(peek)) => {
                let kind = peek.kind;
                parse_block_child(lexer, visitor, kind)?
            }
            None => break (),
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }

    visitor.on_block_leave();

    Ok(())
}

fn parse_block_in_stat<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
    terminator: fn(LexemeKind) -> bool,
) -> Result<(), Error<'a>> {
    visitor.on_block_enter();
    loop {
        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix("return") => {
                break parse_retstat(lexer, visitor, terminator)?;
            }
            Some(Ok(peek)) if terminator(peek.kind) => {
                break ()
            }
            Some(Ok(peek)) => {
                let kind = peek.kind;
                parse_block_child(lexer, visitor, kind)?
            }
            None => return Err(Error::from(ParsingError::EndOfInput)),
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }

    visitor.on_block_leave();

    Ok(())
}

fn parse_block_child<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
    next_kind: LexemeKind<'a>,
) -> Result<(), Error<'a>> {
    match next_kind {
        LexemeKind::Fix(";") => parse_stat_semicolon(lexer, visitor),
        LexemeKind::Fix("::") => parse_stat_label(lexer, visitor),
        LexemeKind::Fix("break") => parse_stat_break(lexer, visitor),
        LexemeKind::Fix("goto") => parse_stat_goto(lexer, visitor),
        LexemeKind::Fix("do") => parse_stat_do(lexer, visitor),
        LexemeKind::Fix("while") => parse_stat_while(lexer, visitor),
        LexemeKind::Fix("if") => parse_stat_if(lexer, visitor),
        LexemeKind::Fix("repeat") => parse_stat_repeat(lexer, visitor),
        LexemeKind::Fix("for") => parse_stat_for(lexer, visitor),
        LexemeKind::Fix("function") => parse_stat_function(lexer, visitor),
        LexemeKind::Fix("local") => parse_stat_local(lexer, visitor),
        _ => parse_stat_assignment_or_functioncall(lexer, visitor),
    }
}

// ------ STAT ------

fn parse_stat_semicolon<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor) // Safe, consume ";"
}

fn parse_stat_assignment_or_functioncall<
    'a,
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone,
>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    visitor.on_stat_assignment_or_functioncall_enter();
    let arg_last = parse_exp_single(lexer, visitor)?;

    match lexer.peek() {
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
            if arg_last {
                let next = lexer.next().unwrap().unwrap();
                return Err(Error::from(ParsingError::AssignToFunction {
                    message: format!(
                        "Cannot assign to function call. {}",
                        err_msg_location(&next)
                    ),
                }));
            }
            parse_stat_assignment_varlist(lexer, visitor)?;
            visitor.on_stat_assignment_leave();
            Ok(())
        }
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix("=") => {
            if arg_last {
                let next = lexer.next().unwrap().unwrap();
                return Err(Error::from(ParsingError::AssignToFunction {
                    message: format!(
                        "Cannot assign to function call. {}",
                        err_msg_location(&next)
                    ),
                }));
            }
            parse_stat_assignment_eq_explist(lexer, visitor)?;
            visitor.on_stat_assignment_leave();
            Ok(())
        }
        // is fn call
        Some(Ok(_)) | None => {
            if !arg_last {
                let next = lexer.next().unwrap().unwrap();
                return Err(Error::from(ParsingError::FunctionNoArgs {
                    message: format!("Function has missing args. {}", err_msg_location(&next)),
                }));
            } else {
                visitor.on_stat_functioncall_leave();
                Ok(())
            }
        }
        Some(Err(_)) => return Err(Error::from(lexer)),
    }
}

fn parse_stat_assignment_varlist<
    'a,
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone,
>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume ","
    loop {
        let arg_last = parse_exp_single(lexer, visitor)?;

        if arg_last {
            // TODO fix me
            return Err(Error::from(ParsingError::AssignToFunction {
                message: format!("Cannot assign to function call. {}", 0),
            }));
        }

        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume ","
                continue;
            }
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix("=") => {
                return parse_stat_assignment_eq_explist(lexer, visitor);
            }
            None => return Ok(()),
            Some(Ok(_)) => {
                let next = lexer.next().unwrap().unwrap();
                return Err(Error::from(ParsingError::UnexpectedLexeme {
                    message: format!(
                        "Expected assignment to one ore more variables. {}",
                        err_msg_location(&next)
                    ),
                    found: next,
                }));
            }
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }
}

fn parse_stat_assignment_eq_explist<
    'a,
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone,
>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "="
    parse_explist(lexer, visitor)
}

fn parse_stat_break<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor) // Safe, consume "break"
}

fn parse_stat_label<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "::"
    next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
    next_with_exact_check(lexer, LexemeKind::Fix("::"), visitor)
}

fn parse_stat_goto<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "goto"
    next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)
}

fn parse_stat_do<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "do"
    parse_block_in_stat(lexer, visitor, |peek_kind| {
        peek_kind == LexemeKind::Fix("end")
    })?;
    next_with_no_check(lexer, visitor) // Safe, consume "end"
}

fn parse_stat_while<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "while"
    parse_exp(lexer, visitor)?;
    next_with_exact_check(lexer, LexemeKind::Fix("do"), visitor)?;
    parse_block_in_stat(lexer, visitor, |peek_kind| {
        peek_kind == LexemeKind::Fix("end")
    })?;
    next_with_no_check(lexer, visitor) // Safe, consume "end"
}

fn parse_stat_repeat<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "repeat"
    parse_block_in_stat(lexer, visitor, |peek_kind| {
        peek_kind == LexemeKind::Fix("until")
    })?;
    next_with_no_check(lexer, visitor)?; // Safe, consume "until"
    parse_exp(lexer, visitor)
}

fn parse_stat_if<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "if"
    parse_exp(lexer, visitor)?;
    next_with_exact_check(lexer, LexemeKind::Fix("then"), visitor)?;

    loop {
        parse_block_in_stat(lexer, visitor, |kind| match kind {
            LexemeKind::Fix("elseif") | LexemeKind::Fix("else") | LexemeKind::Fix("end") => true,
            _ => false,
        })?;

        match lexer.next().unwrap()?.kind {
            LexemeKind::Fix("elseif") => {
                parse_exp(lexer, visitor)?;
                next_with_exact_check(lexer, LexemeKind::Fix("then"), visitor)?;
            }
            LexemeKind::Fix("else") => {
                parse_block_in_stat(lexer, visitor, |kind| kind == LexemeKind::Fix("end"))?;
                return next_with_exact_check(lexer, LexemeKind::Fix("end"), visitor);
            }
            LexemeKind::Fix("end") => return Ok(()),
            _ => unreachable!(),
        }
    }
}

fn parse_stat_for<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "for"
    let count = parse_name_list(lexer, visitor)?;

    match lexer.next() {
        Some(Ok(next)) => match (count, next.kind) {
            (1, LexemeKind::Fix("=")) => parse_stat_for_numeric(lexer, visitor),
            (_, LexemeKind::Fix("in")) => parse_stat_for_generic(lexer, visitor),
            _ => Err(Error::from(ParsingError::UnexpectedLexeme {
                message: format!(
                    "Expected either a numerical or generic for loop. {}",
                    err_msg_location(&next)
                ),
                found: next,
            })),
        },
        None => return Err(Error::from(ParsingError::EndOfInput)),
        Some(Err(e)) => return Err(Error::from(e)),
    }
}

fn parse_stat_for_numeric<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    parse_exp(lexer, visitor)?;
    next_with_exact_check(lexer, LexemeKind::Fix(","), visitor)?;
    parse_exp(lexer, visitor)?;

    match lexer.peek() {
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
            next_with_exact_check(lexer, LexemeKind::Fix(","), visitor)?;
            parse_exp(lexer, visitor)
        }
        Some(Ok(_)) => Ok(()),
        None => return Err(Error::from(ParsingError::EndOfInput)),
        Some(Err(_)) => return Err(Error::from(lexer)),
    }
}

fn parse_stat_for_generic<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    parse_explist(lexer, visitor)?;
    next_with_exact_check(lexer, LexemeKind::Fix("do"), visitor)?;
    parse_block_in_stat(lexer, visitor, |peek_kind| {
        peek_kind == LexemeKind::Fix("end")
    })?;
    next_with_no_check(lexer, visitor) // Safe, consume "end"
}

fn parse_stat_function<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "function"

    // funcname
    loop {
        next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;

        match lexer.peek() {
            Some(Ok(peek)) => {
                match peek.kind {
                    LexemeKind::Fix(".") => {
                        next_with_no_check(lexer, visitor)?; // Safe, consume ","
                        continue;
                    }
                    LexemeKind::Fix(":") => {
                        next_with_no_check(lexer, visitor)?; // Safe, consume ","
                        next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
                        break;
                    }
                    _ => break,
                }
            }
            None => return Err(Error::from(ParsingError::EndOfInput)),
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }

    parse_funcbody(lexer, visitor)
}

fn parse_stat_local<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "local"

    match lexer.peek() {
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix("function") => {
            parse_stat_local_function(lexer, visitor)
        }
        Some(Ok(_)) | None => parse_stat_local_var(lexer, visitor),
        Some(Err(_)) => return Err(Error::from(lexer)),
    }
}

fn parse_stat_local_function<
    'a,
    I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone,
>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "function"
    next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
    parse_funcbody(lexer, visitor)
}

fn parse_stat_local_var<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    // attnamelist
    loop {
        next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;

        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix("<") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume "<"
                next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
                next_with_exact_check(lexer, LexemeKind::Fix(">"), visitor)?
            }
            Some(Ok(_)) | None => (),
            Some(Err(_)) => return Err(Error::from(lexer)),
        };

        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume ","
                continue;
            }
            Some(Ok(_)) | None => break,
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }

    match lexer.peek() {
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix("=") => {
            next_with_no_check(lexer, visitor)?; // Safe, consume "="
            parse_explist(lexer, visitor)
        }
        Some(Ok(_)) | None => Ok(()),
        Some(Err(_)) => return Err(Error::from(lexer)),
    }
}

fn parse_retstat<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
    terminator: fn(LexemeKind) -> bool,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "return"
    match lexer.peek() {
        Some(Ok(peek)) if terminator(peek.kind) => Ok(()),
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix(";") => {
            next_with_no_check(lexer, visitor) // Safe, consume ";"
        }
        Some(Ok(_)) => {
            parse_explist(lexer, visitor)?;

            match lexer.peek() {
                Some(Ok(peek)) if peek.kind == LexemeKind::Fix(";") => {
                    next_with_no_check(lexer, visitor) // Safe, consume ";"
                }
                Some(Ok(_)) | None => Ok(()),
                Some(Err(_)) => return Err(Error::from(lexer)),
            }
        }
        None => Ok(()),
        Some(Err(_)) => return Err(Error::from(lexer)),
    }
}

fn parse_name_list<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<usize, Error<'a>> {
    let mut count: usize = 0;
    loop {
        next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
        count += 1;

        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume ","
                continue;
            }
            Some(Ok(_)) => break Ok(count),
            None => return Err(Error::from(ParsingError::EndOfInput)),
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }
}

// ------ EXP ------

// Example assignment, one of the left side:
//     - `foo[1], foo.a, fn().b, (fn()).c, (fn())['d'] = 1, 2, 3, 4, 5`
//     - `a1()()()["fn"]()["result1"] = "result1"`
//     - error `table() = {}`
// Example function call:
//     - `(a1()()()).print("--")`
//     - `a1()()()["print"]("---")`
//     - `a1()()():print("----")`
//     - error `fn().a`

fn parse_exp_single<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<bool, Error<'a>> {
    // Prefix ::= "Name" or "(exp)"
    match lexer.peek() {
        Some(Ok(peek)) if discriminant_eqal(&peek.kind, &LexemeKind::Name("")) => {
            next_with_no_check(lexer, visitor)?; // Safe, consume "Name"
        }
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix("(") => {
            next_with_no_check(lexer, visitor)?; // Safe, consume "("
            parse_exp(lexer, visitor)?;
            next_with_exact_check(lexer, LexemeKind::Fix(")"), visitor)?;
        }
        Some(Ok(_)) => {
            let next = lexer.next().unwrap().unwrap();
            return Err(Error::from(ParsingError::UnexpectedLexeme {
                message: format!(
                    "Expected either name or prefix (...). {}",
                    err_msg_location(&next)
                ),
                found: next,
            }));
        }
        None => return Err(Error::from(ParsingError::EndOfInput)),
        Some(Err(_)) => return Err(Error::from(lexer)),
    }

    let mut arg_last = false;

    loop {
        match lexer.peek() {
            Some(Ok(peek)) => {
                match peek.kind {
                    LexemeKind::Fix(".") => {
                        arg_last = false;
                        next_with_no_check(lexer, visitor)?; // Safe, consume "."
                        next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
                        // if args next loop
                    }
                    LexemeKind::Fix(":") => {
                        arg_last = false;
                        next_with_no_check(lexer, visitor)?; // Safe, consume ":"
                        next_with_discriminant_check(lexer, LexemeKind::Name(""), visitor)?;
                    }
                    LexemeKind::Fix("[") => {
                        arg_last = false;
                        next_with_no_check(lexer, visitor)?; // Safe, consume "["
                        parse_exp(lexer, visitor)?;
                        next_with_exact_check(lexer, LexemeKind::Fix("]"), visitor)?;
                    }
                    // treat every following (..) as a fn call
                    // https://www.lua.org/manual/5.4/manual.html#3.3.1
                    LexemeKind::Fix("(") => {
                        arg_last = true;
                        next_with_no_check(lexer, visitor)?; // Safe, consume "("
                        match lexer.peek() {
                            Some(Ok(peek)) if peek.kind == LexemeKind::Fix(")") => (),
                            Some(Ok(_)) | None => parse_explist(lexer, visitor)?,
                            Some(Err(_)) => return Err(Error::from(lexer)),
                        }
                        next_with_exact_check(lexer, LexemeKind::Fix(")"), visitor)?;
                    }
                    // WHAT IN THE ACTUAL FUCK!!
                    // - `print"Hello, World!"`
                    // - `multi_print"a""b"`
                    // - `getTable"a".a`
                    LexemeKind::StringLiteral(_) => {
                        arg_last = true;
                        next_with_no_check(lexer, visitor)?; // Safe, consume "Name"
                    }
                    // - `print{}`
                    // - `multi_print{}{}`
                    // - `getTable{}.a`
                    LexemeKind::Fix("{") => {
                        arg_last = true;
                        parse_table(lexer, visitor)?;
                    }
                    _ => break,
                }
            }
            None => break,
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }

    Ok(arg_last)
}

fn parse_explist<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    loop {
        parse_exp(lexer, visitor)?;

        match lexer.peek() {
            Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume ","
                continue;
            }
            Some(Ok(_)) | None => return Ok(()),
            Some(Err(_)) => return Err(Error::from(lexer)),
        }
    }
}

fn parse_exp<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    visitor.on_exp_enter();

    loop {
        let peek = match lexer.peek() {
            Some(Ok(peek)) => peek,
            None => return Err(Error::from(ParsingError::EndOfInput)),
            Some(Err(_)) => return Err(Error::from(lexer)),
        };

        match peek.kind {
            LexemeKind::Fix("{") => parse_table(lexer, visitor)?,
            LexemeKind::Fix("function") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume "function"
                parse_funcbody(lexer, visitor)?;
            }
            LexemeKind::Fix("nil")
            | LexemeKind::Fix("true")
            | LexemeKind::Fix("false")
            | LexemeKind::Number(_)
            | LexemeKind::StringLiteral(_)
            | LexemeKind::Fix("...") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume
            }
            // unop
            LexemeKind::Fix("-")
            | LexemeKind::Fix("not")
            | LexemeKind::Fix("#")
            | LexemeKind::Fix("~") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume unop
                continue;
            }
            _ => _ = parse_exp_single(lexer, visitor)?,
        }

        let peek = match lexer.peek() {
            Some(Ok(peek)) => peek,
            None => break (),
            Some(Err(_)) => return Err(Error::from(lexer)),
        };

        // maybe binop
        match peek.kind {
            LexemeKind::Fix("+")
            | LexemeKind::Fix("-")
            | LexemeKind::Fix("*")
            | LexemeKind::Fix("/")
            | LexemeKind::Fix("//")
            | LexemeKind::Fix("^")
            | LexemeKind::Fix("%")
            | LexemeKind::Fix("&")
            | LexemeKind::Fix("~")
            | LexemeKind::Fix("|")
            | LexemeKind::Fix(">>")
            | LexemeKind::Fix("<<")
            | LexemeKind::Fix("..")
            | LexemeKind::Fix("<")
            | LexemeKind::Fix("<=")
            | LexemeKind::Fix(">")
            | LexemeKind::Fix(">=")
            | LexemeKind::Fix("==")
            | LexemeKind::Fix("~=")
            | LexemeKind::Fix("and")
            | LexemeKind::Fix("or") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume binop
                continue;
            }
            _ => break (),
        }
    };

    visitor.on_exp_leave();

    Ok(())
}

fn parse_funcbody<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_exact_check(lexer, LexemeKind::Fix("("), visitor)?;

    // parlist
    match lexer.peek() {
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix("...") => {
            next_with_no_check(lexer, visitor)?; // Safe, consume "..."
        }
        Some(Ok(peek)) if peek.kind == LexemeKind::Fix(")") => (),
        Some(Ok(_)) => {
            // different namelist
            loop {
                match lexer.next() {
                    Some(Ok(next)) if next.kind == LexemeKind::Fix("...") => break,
                    Some(Ok(next)) if discriminant_eqal(&next.kind, &LexemeKind::Name("")) => (),
                    Some(Ok(next)) => {
                        return Err(Error::from(ParsingError::UnexpectedLexeme {
                            message: format!(
                                "Expected either name or spread \"...\". {}",
                                err_msg_location(&next)
                            ),
                            found: next,
                        }))
                    }
                    None => return Err(Error::from(ParsingError::EndOfInput)),
                    Some(Err(e)) => return Err(Error::from(e)),
                };

                match lexer.peek() {
                    Some(Ok(peek)) if peek.kind == LexemeKind::Fix(",") => {
                        next_with_no_check(lexer, visitor)?; // Safe, consume ","
                        continue;
                    }
                    Some(Ok(peek)) if peek.kind == LexemeKind::Fix(")") => {
                        break;
                    }
                    Some(Ok(_)) => {
                        let next = lexer.next().unwrap().unwrap();
                        return Err(Error::from(ParsingError::UnexpectedLexeme {
                            message: format!(
                                "Expected another argument or closing bracket. {}",
                                err_msg_location(&next)
                            ),
                            found: next,
                        }));
                    }
                    None => return Err(Error::from(ParsingError::EndOfInput)),
                    Some(Err(_)) => return Err(Error::from(lexer)),
                }
            }
        }
        None => return Err(Error::from(ParsingError::EndOfInput)),
        Some(Err(_)) => return Err(Error::from(lexer)),
    };

    next_with_exact_check(lexer, LexemeKind::Fix(")"), visitor)?;
    parse_block_in_stat(lexer, visitor, |peek_kind| {
        peek_kind == LexemeKind::Fix("end")
    })?;
    next_with_no_check(lexer, visitor) // Safe, consume "end"
}

fn parse_table<'a, I: Iterator<Item = Result<Lexeme<'a>, LexingError<'a>>> + Clone>(
    lexer: &mut Peekable<I>,
    visitor: &mut impl ParserVisitor<'a>,
) -> Result<(), Error<'a>> {
    next_with_no_check(lexer, visitor)?; // Safe, consume "{"

    loop {
        let peek = match lexer.peek() {
            Some(Ok(peek)) => peek,
            None => return Err(Error::from(ParsingError::EndOfInput)),
            Some(Err(_)) => return Err(Error::from(lexer)),
        };

        // field
        match peek.kind {
            LexemeKind::Fix("}") => break,
            LexemeKind::Fix("[") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume "["
                parse_exp(lexer, visitor)?;
                next_with_exact_check(lexer, LexemeKind::Fix("]"), visitor)?;
                next_with_exact_check(lexer, LexemeKind::Fix("="), visitor)?;
                parse_exp(lexer, visitor)?;
            }
            LexemeKind::Name(_) => {
                // Removing this clone is possible but doing it this way is much more reasonable.
                // You would need to split parse_exp and parse_exp_single
                // Removing clone would make this function consume "Name" early but it should only be consumed in
                // parse_exp. This is in conflict with #2.
                let mut lexer_clone = lexer.clone();
                next_with_no_check(&mut lexer_clone, visitor)?; // Safe, consume "Name"

                let peek = match lexer_clone.peek() {
                    Some(Ok(peek)) => peek,
                    None => return Err(Error::from(ParsingError::EndOfInput)),
                    Some(Err(_)) => return Err(Error::from(lexer_clone)),
                };

                // Name is ambiguous here
                match peek.kind {
                    // string field
                    LexemeKind::Fix("=") => {
                        next_with_no_check(lexer, visitor)?; // Safe, consume "Name"
                        next_with_no_check(lexer, visitor)?; // Safe, consume "="
                        parse_exp(lexer, visitor)?;
                    }
                    // exp_prefix,
                    _ => parse_exp(lexer, visitor)?,
                }
            }
            _ => parse_exp(lexer, visitor)?,
        }

        // fieldsep
        let peek = match lexer.peek() {
            Some(Ok(peek)) => peek,
            None => return Err(Error::from(ParsingError::EndOfInput)),
            Some(Err(_)) => return Err(Error::from(lexer)),
        };

        match peek.kind {
            LexemeKind::Fix("}") => break,
            LexemeKind::Fix(",") | LexemeKind::Fix(";") => {
                next_with_no_check(lexer, visitor)?; // Safe, consume "fieldsep"
                continue;
            }
            _ => {
                let next = lexer.next().unwrap().unwrap();
                return Err(Error::from(ParsingError::UnexpectedLexeme {
                    message: format!(
                        "Expected another field or closing curly bracket. {}",
                        err_msg_location(&next)
                    ),
                    found: next,
                }));
            }
        }
    }

    next_with_exact_check(lexer, LexemeKind::Fix("}"), visitor)
}

#[cfg(test)]
mod tests {
    use crate::lexing::Lexer;

    use super::{parse_top_block, NopVisitor};
    use test_case::test_case;

    // PARSING TESTING ONLY
    // NO AST
    // NO RUNTIME fails
    // TODO return must be last statement
    // TODO multiple statement tests, to check if consumed correctly

    #[test]
    fn parse_empty_input() {
        let mut lexer = Lexer::from("").peekable();
        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    // ------ STAT ------

    #[test_case(";"; "single semicolon")]
    #[test_case(";;;"; "multiple semicolons")]
    fn parse_stat_semicolon_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a = 1"; "name")]
    #[test_case("a, b, c = 1, true, 'asdf'"; "multi name")]
    #[test_case("foo.a = 1"; "table")]
    #[test_case("fn().a = 1"; "fn table return with name index")]
    #[test_case("fn()['a'] = 1"; "fn table return with index")]
    #[test_case("foo['a']['a'] = 1"; "table with multi index")]
    #[test_case("fn()['a']['a'] = 1"; "fn table return with multi index")]
    #[test_case("(fn()).a = 1"; "fn table return in bracket")]
    #[test_case("(fn())[1] = 1"; "fn table return in bracket with angle bracket")]
    #[test_case("a1()()().exmaple = 1"; "edge case 1")]
    #[test_case("a1()()()['test'] = 2"; "edge case 2")]
    #[test_case("a1()()()['fn']()['result1'] = 3"; "edge case 3")]
    #[test_case("getTable'a'.a = true"; "edge case 4")]
    #[test_case("getTable{}.a = true"; "edge case 5")]
    #[test_case("(fn())[2 - 1] = 21"; "edge case 6")]
    fn parse_stat_assignment_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("print()"; "empty arg")]
    #[test_case("print('Hello, World!')"; "string arg")]
    #[test_case("print{}"; "table without brackets")]
    #[test_case("p()('Hello, p!')"; "currying")]
    #[test_case("a.print('-')"; "table call")]
    #[test_case("a1()()().print('--')"; "edge case 1")]
    #[test_case("a1()()()['print']('---')"; "edge case 2")]
    #[test_case("a1()()():print('----')"; "edge case 3")]
    #[test_case("print'Hello, World!'"; "edge case 4")]
    #[test_case("print{}"; "edge case 5")]
    #[test_case("multi_print'a''b'"; "edge case 6")]
    #[test_case("multi_print{}{}"; "edge case 7")]
    #[test_case("multi_print'a'{}"; "edge case 8")]
    #[test_case("multi_print{}'b'"; "edge case 9")]
    #[test_case("(a1()()()).print('-----')"; "edge case 10")]
    fn parse_stat_functioncall_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("::name::")]
    fn parse_stat_label_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("break")]
    fn parse_stat_break_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("goto example")]
    #[test_case("goto anyName")]
    fn parse_stat_goto_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("do end")]
    #[test_case("do break end")]
    fn parse_stat_do_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("while true do end")]
    #[test_case("while true do break end")]
    fn parse_stat_while_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("repeat until true")]
    #[test_case("repeat break until true")]
    fn parse_stat_repeat_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("if false then end")]
    #[test_case("if false then else end")]
    #[test_case("if false then elseif true then end")]
    #[test_case("if false then elseif true then elseif true then else end")]
    fn parse_stat_if_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("for name = true, 1 do end")]
    #[test_case("for name = true, 1, 'thing' do break end")]
    fn parse_stat_for_numeric_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("for var1 in 1 do end")]
    #[test_case("for var1 in 1, 2, 3 do end")]
    #[test_case("for var1, var2, var3 in 1 do end")]
    #[test_case("for var1, var2, var3 in 1, 2, 3 do end")]
    fn parse_stat_for_generic_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("function f() end"; "empty")]
    #[test_case("function f(...) end"; "empty variadic")]
    #[test_case("function f(a, b) end"; "multiple")]
    #[test_case("function f(a, b, ...) end"; "multiple variadic")]
    #[test_case("function f:z() end"; "colon end")]
    #[test_case("function f.g.h:z() end"; "dot name colon end")]
    fn parse_stat_function_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("local function f() end"; "empty")]
    #[test_case("local function f(...) end"; "empty variadic")]
    #[test_case("local function f(a, b) end"; "multiple")]
    #[test_case("local function f(a, b, ...) end"; "multiple variadic")]
    fn parse_stat_local_function_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("local x")]
    #[test_case("local x <const>")]
    #[test_case("local x, y, z")]
    #[test_case("local x <close>, y <close>, z <const>")]
    #[test_case("local x = 1")]
    #[test_case("local x <const> = 1")]
    #[test_case("local x, y, z = 1, true, 'asdf'")]
    #[test_case("local x <close>, y <close>, z <const> = 1, true, 'asdf'")]
    #[test_case("local x = 2.35")]
    fn parse_stat_local_var_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("return"; "void")]
    #[test_case("return;"; "void semicolon")]
    #[test_case("return true"; "one")]
    #[test_case("return true;"; "one semicolon")]
    #[test_case("return true, 1, 'asdf'"; "multiple")]
    #[test_case("return true, 1, 'asdf';"; "multiple semicolon")]
    fn parse_retstat_top_block_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("do return end"; "void")]
    #[test_case("do return; end"; "void semicolon")]
    #[test_case("do return true end"; "one")]
    #[test_case("do return true; end"; "one semicolon")]
    #[test_case("do return true, 1, 'asdf' end"; "multiple")]
    #[test_case("do return true, 1, 'asdf'; end"; "multiple semicolon")]
    fn parse_retstat_stat_block_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a = nil")]
    #[test_case("a = false")]
    #[test_case("a = true")]
    #[test_case("a = Numeral")]
    #[test_case("a = 'string'")]
    #[test_case("a = ...")]
    #[test_case("a = function() end")]
    #[test_case("a = b"; "name")]
    #[test_case("a = b(1)"; "name function")]
    #[test_case("a = b.c(1)"; "name dot name function")]
    #[test_case("a = (1)"; "prefix")]
    #[test_case("b = {}")]
    fn parse_exp_single_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a = -b"; "minus 1")]
    #[test_case("a = - - -b"; "minus 3")] // spacing because of comment
    #[test_case("a = not b"; "not 1")]
    #[test_case("a = not not not b"; "not 3")]
    #[test_case("a = #b"; "# 1")]
    #[test_case("a = ###b"; "# 3")]
    #[test_case("a = ~b"; "tilde 1")]
    #[test_case("a = ~~~b"; "tilde 3")]
    fn parse_exp_unop_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a1 = 1 + 2")]
    #[test_case("a2 = 1 - 2")]
    #[test_case("a3 = 1 * 2")]
    #[test_case("a4 = 1 / 2")]
    #[test_case("a5 = 1 // 2")]
    #[test_case("a6 = 1 ^ 2")]
    #[test_case("a7 = 1 % 2")]
    #[test_case("a8 = 1 & 2")]
    #[test_case("a9 = 1 ~ 2")]
    #[test_case("a10 = 1 | 2")]
    #[test_case("a11 = 1 >> 2")]
    #[test_case("a12 = 1 << 2")]
    #[test_case("a13 = 1 .. 2")]
    #[test_case("a14 = 1 < 2")]
    #[test_case("a15 = 1 <= 2")]
    #[test_case("a16 = 1 > 2")]
    #[test_case("a17 = 1 >= 2")]
    #[test_case("a18 = 1 == 2")]
    #[test_case("a19 = 1 ~= 2")]
    #[test_case("a20 = 1 and 2")]
    #[test_case("a21 = 1 or 2")]
    fn parse_exp_binop_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a = (1)")]
    #[test_case("a = (((3)))")]
    fn parse_exp_nesting_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a = 3 * ~-(1 + 2)")]
    #[test_case("a = foo(bar(baz(thing, 12)), 'as')")]
    #[test_case("a = 'str1 ['..tostring(op)..'] str2'")]
    #[test_case("a = self[3] or 0")]
    #[test_case("a[#a + 1] = #b.code + 1")]
    #[test_case("myTable[math.random(1, 10)] = math.sqrt(25)")]
    #[test_case("myTable[i] = i % 2 == 0 and 'even' or 'odd'")]
    #[test_case("myTable['key' .. i] = 'value' .. i")]
    fn parse_exp_mixed_no_error(input: &'static str) {
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }

    #[test_case("a = {}"; "empty")]
    #[test_case("a = {named = 1}"; "named")]
    #[test_case("a = {[1] = 1}"; "indexed")]
    #[test_case("a = {fn()}"; "expresion 1")]
    #[test_case("a = {3 * ~-(1 + 2)}"; "expresion 2")]
    #[test_case("a = {'a', 'b'}"; "comma separator")]
    #[test_case("a = {'a'; 'b'}"; "semicolon separator")]
    #[test_case("a = {a, a}"; "name list")]
    #[test_case("a = {['a'] = 1,}"; "1 item separator end")]
    #[test_case("a = {['a'] = 1, b = 1,}"; "2 items separator end")]
    #[test_case("a = {a, b, c = 1, 'a', 3 / 3,}"; "mixed")]
    #[test_case("a = {b = { c = {}}, {{{}}}}"; "nested")]
    #[test_case("a = {a .. b}"; "concat")]
    #[test_case("a = {a or 0;}"; "or")]
    #[test_case("a = {{pattern}, opts[option] and 'enable' or 'disable'}"; "binop mixed")]
    fn parse_table_no_error(input: &'static str) {
        println!("{:?}", input);
        println!(
            "{:?}",
            Lexer::from(input)
                .into_iter()
                .filter_map(|e| e.ok())
                .collect::<Vec<_>>()
        );
        let mut lexer = Lexer::from(input).peekable();

        parse_top_block(&mut lexer, &mut NopVisitor::new()).expect("no error");
    }
}
