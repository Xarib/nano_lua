use std::ops::Not;

use crate::ast::{AstExpr, AstVisitor};


#[derive(thiserror::Error, Debug)]
pub enum RuntimeError {
    #[error("Coersion not implemented: {0}")]
    CoersionNotImplemented(String),
}

#[derive(Clone, Debug)]
pub enum Type {
    Boolean(bool),
    Nil
}

impl Type {
    fn and(lhs: Type, rhs: Type) -> Result<Type, RuntimeError> {
        match (lhs, rhs) {
            (Self::Boolean(lhs), Self::Boolean(rhs)) => Ok(Self::Boolean(lhs && rhs)),
            (lhs, rhs) => Err(RuntimeError::CoersionNotImplemented(format!("{:?} and {:?}", lhs, rhs))),
        }
    }
}

impl Not for Type {
    type Output = Result<Type, RuntimeError>;

    fn not(self) -> Self::Output {
        match self {
            Self::Boolean(val) => Ok(Self::Boolean(!val)),
            _ => Err(RuntimeError::CoersionNotImplemented(format!("not {:?}", self))),
        }
    }
}

struct Runtime {}

// TODO implement ast visitor

#[cfg(test)]
mod tests {

    #[test]
    fn temp1() {
        todo!()
    }
}

