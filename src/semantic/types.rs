use crate::lexer::token::Literal;
use crate::parser::ast::{BinaryOp, Type as DeclaredType, UnaryOp};

// ============================================================
// SEMANTIC TYPES
// ============================================================

/// Represents the types understood by semantic analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticType {
    Int,
    Float,
    Bool,
    String,
}

impl SemanticType {
    /// Converts a parser-level declared type into a semantic type.
    pub fn from_declared_type(ty: DeclaredType) -> Self {
        match ty {
            DeclaredType::Int => Self::Int,
            DeclaredType::Float => Self::Float,
            DeclaredType::Bool => Self::Bool,
            DeclaredType::String => Self::String,
        }
    }

    /// Determines the semantic type of a literal.
    pub fn from_literal(literal: &Literal) -> Self {
        match literal {
            Literal::Integer(_) => Self::Int,
            Literal::Float(_) => Self::Float,
            Literal::Boolean(_) => Self::Bool,
            Literal::String(_) => Self::String,
        }
    }

    /// Checks whether this type is numeric.
    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Int | Self::Float)
    }

    /// Determines the result type of a unary operation.
    pub fn unary_result(self, operator: UnaryOp) -> Result<Self, TypeError> {
        match (operator, self) {
            (UnaryOp::Negate, Self::Int) => Ok(Self::Int),

            (UnaryOp::Negate, Self::Float) => Ok(Self::Float),

            (UnaryOp::Not, Self::Bool) => Ok(Self::Bool),

            _ => Err(TypeError::InvalidUnary {
                operator,
                operand: self,
            }),
        }
    }

    /// Determines the result type of a binary operation.
    pub fn binary_result(self, operator: BinaryOp, right: Self) -> Result<Self, TypeError> {
        use BinaryOp::*;

        match operator {
            // Arithmetic
            Add => {
                // If either operand is a string, addition means concatenation.
                // The other operand is converted to its textual representation at runtime.
                if self == Self::String || right == Self::String {
                    Ok(Self::String)
                } else if self == right && self.is_numeric() {
                    Ok(self)
                } else {
                    Err(TypeError::InvalidBinary {
                        operator,
                        left: self,
                        right,
                    })
                }
            }

            Subtract | Multiply | Divide => {
                if self == right && self.is_numeric() {
                    Ok(self)
                } else {
                    Err(TypeError::InvalidBinary {
                        operator,
                        left: self,
                        right,
                    })
                }
            }

            Modulo => {
                if self == Self::Int && right == Self::Int {
                    Ok(Self::Int)
                } else {
                    Err(TypeError::InvalidBinary {
                        operator,
                        left: self,
                        right,
                    })
                }
            }

            // Equality
            Equal | NotEqual => {
                if self == right {
                    Ok(Self::Bool)
                } else {
                    Err(TypeError::InvalidBinary {
                        operator,
                        left: self,
                        right,
                    })
                }
            }

            // Relational comparisons
            Less | Greater | LessEqual | GreaterEqual => {
                if self == right && self.is_numeric() {
                    Ok(Self::Bool)
                } else {
                    Err(TypeError::InvalidBinary {
                        operator,
                        left: self,
                        right,
                    })
                }
            }

            // Logical
            And | Or => {
                if self == Self::Bool && right == Self::Bool {
                    Ok(Self::Bool)
                } else {
                    Err(TypeError::InvalidBinary {
                        operator,
                        left: self,
                        right,
                    })
                }
            }
        }
    }
}

// ============================================================
// TYPE ERRORS
// ============================================================

/// Describes why an operation has incompatible types.
///
/// These are internal type-checking errors.
/// The semantic analyzer will later convert them into
/// user-facing semantic diagnostics with source locations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeError {
    InvalidUnary {
        operator: UnaryOp,
        operand: SemanticType,
    },

    InvalidBinary {
        operator: BinaryOp,
        left: SemanticType,
        right: SemanticType,
    },
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidUnary { operator, operand } => {
                write!(
                    f,
                    "Operator {:?} cannot be applied to {:?}",
                    operator, operand
                )
            }

            Self::InvalidBinary {
                operator,
                left,
                right,
            } => {
                write!(
                    f,
                    "Operator {:?} cannot be applied to {:?} and {:?}",
                    operator, left, right
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_types() {
        assert_eq!(
            SemanticType::from_literal(&Literal::Integer(10)),
            SemanticType::Int
        );

        assert_eq!(
            SemanticType::from_literal(&Literal::Float(2.5)),
            SemanticType::Float
        );

        assert_eq!(
            SemanticType::from_literal(&Literal::Boolean(true)),
            SemanticType::Bool
        );

        assert_eq!(
            SemanticType::from_literal(&Literal::String("hello".into())),
            SemanticType::String
        );
    }

    #[test]
    fn test_strict_numeric_arithmetic() {
        assert_eq!(
            SemanticType::Int.binary_result(BinaryOp::Add, SemanticType::Int),
            Ok(SemanticType::Int)
        );

        assert_eq!(
            SemanticType::Float.binary_result(BinaryOp::Multiply, SemanticType::Float),
            Ok(SemanticType::Float)
        );

        assert!(
            SemanticType::Int
                .binary_result(BinaryOp::Add, SemanticType::Float)
                .is_err()
        );
    }

    #[test]
    fn test_string_concatenation() {
        assert_eq!(
            SemanticType::String.binary_result(BinaryOp::Add, SemanticType::String),
            Ok(SemanticType::String)
        );
        assert_eq!(
            SemanticType::String.binary_result(BinaryOp::Add, SemanticType::Int),
            Ok(SemanticType::String)
        );
        assert_eq!(
            SemanticType::String.binary_result(BinaryOp::Add, SemanticType::Float),
            Ok(SemanticType::String)
        );
        assert_eq!(
            SemanticType::Bool.binary_result(BinaryOp::Add, SemanticType::String),
            Ok(SemanticType::String)
        );
        assert_eq!(
            SemanticType::Int.binary_result(BinaryOp::Add, SemanticType::Bool),
            Err(TypeError::InvalidBinary {
                operator: BinaryOp::Add,
                left: SemanticType::Int,
                right: SemanticType::Bool,
            })
        );

        assert!(
            SemanticType::String
                .binary_result(BinaryOp::Subtract, SemanticType::String)
                .is_err()
        );
    }

    #[test]
    fn test_comparison_results() {
        assert_eq!(
            SemanticType::Int.binary_result(BinaryOp::Greater, SemanticType::Int),
            Ok(SemanticType::Bool)
        );

        assert_eq!(
            SemanticType::Bool.binary_result(BinaryOp::Equal, SemanticType::Bool),
            Ok(SemanticType::Bool)
        );

        assert!(
            SemanticType::String
                .binary_result(BinaryOp::Less, SemanticType::String)
                .is_err()
        );
    }

    #[test]
    fn test_logical_operations() {
        assert_eq!(
            SemanticType::Bool.binary_result(BinaryOp::And, SemanticType::Bool),
            Ok(SemanticType::Bool)
        );

        assert!(
            SemanticType::Int
                .binary_result(BinaryOp::And, SemanticType::Int)
                .is_err()
        );
    }

    #[test]
    fn test_unary_operations() {
        assert_eq!(
            SemanticType::Int.unary_result(UnaryOp::Negate),
            Ok(SemanticType::Int)
        );

        assert_eq!(
            SemanticType::Bool.unary_result(UnaryOp::Not),
            Ok(SemanticType::Bool)
        );

        assert!(SemanticType::String.unary_result(UnaryOp::Negate).is_err());
    }

    #[test]
    fn test_modulo_requires_integers() {
        assert_eq!(
            SemanticType::Int.binary_result(BinaryOp::Modulo, SemanticType::Int),
            Ok(SemanticType::Int)
        );

        assert!(
            SemanticType::Float
                .binary_result(BinaryOp::Modulo, SemanticType::Float)
                .is_err()
        );
    }
}
