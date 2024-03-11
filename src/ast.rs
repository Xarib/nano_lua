use std::{collections::VecDeque, rc::Rc, cell::RefCell, fmt::Display};

use crate::{lexing::Lexeme, parsing::ParserVisitor};

#[derive(Debug)]
struct RawAstNode<'a> {
    kind: NodeKind,
    children: Vec<NodeChild<'a>>
}

impl RawAstNode<'_> {
    fn new(kind: NodeKind) -> Self {
        Self {
            kind,
            children: Vec::new(),
        }
    }
}

#[derive(Debug)]
enum NodeKind {
    Block,
    TBD,
    FunctionCall,
    Assignment,
    If,
    Exp,
}

#[derive(Debug)]
enum NodeChild<'a> {
    Node(Rc<RefCell<RawAstNode<'a>>>),
    Leaf(Lexeme<'a>),
}

#[derive(Debug)]
pub struct AstBuilder<'a> {
    node_stack: VecDeque<Rc<RefCell<RawAstNode<'a>>>>,
    root: Rc<RefCell<RawAstNode<'a>>>,
}


impl AstBuilder<'_> {
    pub fn new() -> Self {
        Self {
            node_stack: VecDeque::new(),
            root: Rc::new(RefCell::new(RawAstNode::new(NodeKind::Block))),
        }
    }

    fn add_node(&mut self, kind: NodeKind) {
        let new_node = Rc::new(RefCell::new(RawAstNode::new(kind)));

        let parent = self.node_stack.back_mut().unwrap();
        parent.borrow_mut().children.push(NodeChild::Node(new_node.clone()));

        self.node_stack.push_back(new_node);
    }
}

impl<'a> ParserVisitor<'a> for AstBuilder<'a> {
    fn on_lexeme(&mut self, lexeme: Lexeme<'a>) {
        if let Some(parent) = self.node_stack.back_mut() {
            let mut d = parent.borrow_mut();
            d.children.push(NodeChild::Leaf(lexeme));
        }
    }

    fn on_block_enter(&mut self) {
        let node = if let Some(parent) = self.node_stack.back_mut() {
            let new_node = Rc::new(RefCell::new(RawAstNode::new(NodeKind::Block)));

            parent.borrow_mut().children.push(NodeChild::Node(new_node.clone()));

            new_node
        } else {
            self.root.clone()
        };

        self.node_stack.push_back(node);
    }

    fn on_block_leave(&mut self) {
        _ = self.node_stack.pop_back();
    }

    fn on_stat_assignment_or_functioncall_enter(&mut self) {
        self.add_node(NodeKind::TBD);
    }

    fn on_stat_assignment_leave(&mut self) {
        let parent = self.node_stack.pop_back().unwrap();
        parent.borrow_mut().kind = NodeKind::Assignment;
    }

    fn on_stat_functioncall_leave(&mut self) {
        let parent = self.node_stack.pop_back().unwrap();
        parent.borrow_mut().kind = NodeKind::FunctionCall;
    }

    fn on_exp_enter(&mut self) {
        self.add_node(NodeKind::Exp);
    }

    fn on_exp_leave(&mut self) {
        _ = self.node_stack.pop_back();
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
        let mut lexer = Lexer::from("print('Hello World!')").peekable();
        let mut builder = AstBuilder::new();
        parse_top_block(&mut lexer, &mut builder).expect("no error");
        println!("{:#?}", builder.root);
        todo!()
    }
}
