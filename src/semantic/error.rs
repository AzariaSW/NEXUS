use crate::parser::ast::{BinaryOp, IncrementOp, NodeId, Span, UnaryOp};

use super::types::SemanticType;

/// The category of a semantic error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticErrorKind {
    DuplicateDeclaration {
        name: String,
    },

    UndeclaredVariable {
        name: String,
    },

    TypeMismatch {
        expected: SemanticType,
        actual: SemanticType,
    },

    InvalidUnaryOperation {
        operator: UnaryOp,
        operand: SemanticType,
    },

    InvalidIncrementOperation {
        operator: IncrementOp,
        operand: SemanticType,
    },

    InvalidBinaryOperation {
        operator: BinaryOp,
        left: SemanticType,
        right: SemanticType,
    },

    NonBooleanCondition {
        actual: SemanticType,
    },
}

/// A semantic diagnostic associated with an AST node.
#[derive(Debug, Clone)]
pub struct SemanticError {
    pub kind: SemanticErrorKind,
    pub node_id: NodeId,
    pub span: Span,
}

impl std::fmt::Display for SemanticError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            SemanticErrorKind::DuplicateDeclaration { name } => {
                write!(f, "Variable '{}' is already declared in this scope", name)
            }

            SemanticErrorKind::UndeclaredVariable { name } => {
                write!(f, "Variable '{}' has not been declared", name)
            }

            SemanticErrorKind::TypeMismatch { expected, actual } => {
                write!(
                    f,
                    "Type mismatch: expected {:?}, found {:?}",
                    expected, actual
                )
            }

            SemanticErrorKind::InvalidUnaryOperation { operator, operand } => {
                write!(
                    f,
                    "Unary operator {:?} cannot be applied to {:?}",
                    operator, operand
                )
            }

            SemanticErrorKind::InvalidIncrementOperation { operator, operand } => {
                write!(
                    f,
                    "Increment/decrement operator {:?} cannot be applied to {:?}",
                    operator, operand
                )
            }

            SemanticErrorKind::InvalidBinaryOperation {
                operator,
                left,
                right,
            } => {
                write!(
                    f,
                    "Binary operator {:?} cannot be applied to {:?} and {:?}",
                    operator, left, right
                )
            }

            SemanticErrorKind::NonBooleanCondition { actual } => {
                write!(f, "Condition must be bool, found {:?}", actual)
            }
        }
    }
}
