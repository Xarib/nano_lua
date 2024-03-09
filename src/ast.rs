use std::collections::VecDeque;

use crate::{lexing::Lexeme, parsing::ParserVisitor};

#[derive(Debug)]
pub struct AstBuilder<'a> {
    block_stack: Vec<AstBlock<'a>>,
    lexemes: VecDeque<Lexeme<'a>>,
}

impl AstBuilder<'_> {
    pub fn new() -> Self {
        Self {
            block_stack: Vec::new(),
            lexemes: VecDeque::new(),
        }
    }
}

impl<'a> ParserVisitor<'a> for AstBuilder<'a> {
    fn on_lexeme(&mut self, lexeme: Lexeme<'a>) {
        println!("add {:?}", lexeme);
        self.lexemes.push_back(lexeme);
    }

    fn on_block_enter(&mut self) {
        println!("on_block_enter");
    }

    fn on_block_leave(&mut self) {
        println!("on_block_leave");
    }

    fn on_exp_enter(&mut self) {
        // receiver
        println!("on_exp_enter");
    }

    fn on_exp_leave(&mut self) {
        println!("on_exp_leave");
    }
}

#[derive(Debug)]
pub struct AstBlock<'a> {
    statements: Vec<AstStat<'a>>,
    return_stat: Vec<AstExpr<'a>>
}

#[derive(Debug)]
pub struct AstVar {
}

#[derive(Debug)]
pub enum AstStat<'a> {
    Empty,
    Assignment(Vec<AstVar>, Vec<AstExpr<'a>>),
    If(AstExpr<'a>, AstBlock<'a>, Vec<(AstExpr<'a>, AstBlock<'a>)>, Option<AstBlock<'a>>),
}

#[derive(Debug)]
pub enum AstExpr<'a> {
    Variable(String),
    Constant(AstType),
    Unop(Unop, &'a AstExpr<'a>),
    Binop(BinOp, &'a AstExpr<'a>, &'a AstExpr<'a>),
}

#[derive(Debug)]
pub enum AstType {
    Boolean(bool),
    Nil
}

#[derive(Debug)]
pub enum Unop {
    Not,
}

#[derive(Debug)]
pub enum BinOp {
    And,
}

trait Visitable {
    fn visit();
}

pub trait AstVisitor {
    fn visit(&mut self, node: u32);
}

#[cfg(test)]
mod tests {
    use crate::{lexing::Lexer, parsing::parse_top_block};

    use super::AstBuilder;

    #[test]
    fn temp1() {
        let mut lexer = Lexer::from("a = 1").peekable();
        let mut builder = AstBuilder::new();
        parse_top_block(&mut lexer, &mut builder).expect("no error");

        println!("{:#?}", builder);
        todo!()
    }
}
