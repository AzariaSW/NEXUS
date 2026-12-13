use std::fmt;

use crate::lexer::token::Literal;
use crate::semantic::types::SemanticType;

/// Represents a value stored or manipulated by the virtual machine.
#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeValue {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    String(String),
}

impl RuntimeValue {
    /// Converts a compiler literal into a runtime value.
    pub fn from_literal(literal: &Literal) -> Self {
        match literal {
            Literal::Integer(value) => Self::Integer(*value),
            Literal::Float(value) => Self::Float(*value),
            Literal::Boolean(value) => Self::Boolean(*value),
            Literal::String(value) => Self::String(value.clone()),
        }
    }

    /// Returns the semantic type of this runtime value.
    pub fn semantic_type(&self) -> SemanticType {
        match self {
            Self::Integer(_) => SemanticType::Int,
            Self::Float(_) => SemanticType::Float,
            Self::Boolean(_) => SemanticType::Bool,
            Self::String(_) => SemanticType::String,
        }
    }
}

/// Allows runtime values to be printed.
impl fmt::Display for RuntimeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(value) => write!(f, "{}", value),
            Self::Float(value) => write!(f, "{}", value),
            Self::Boolean(value) => write!(f, "{}", value),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integer_conversion() {
        let value = RuntimeValue::from_literal(&Literal::Integer(42));

        assert_eq!(value, RuntimeValue::Integer(42));
        assert_eq!(value.semantic_type(), SemanticType::Int);
    }

    #[test]
    fn test_float_conversion() {
        let value = RuntimeValue::from_literal(&Literal::Float(3.14));

        assert_eq!(value, RuntimeValue::Float(3.14));
        assert_eq!(value.semantic_type(), SemanticType::Float);
    }

    #[test]
    fn test_boolean_conversion() {
        let value = RuntimeValue::from_literal(&Literal::Boolean(true));

        assert_eq!(value, RuntimeValue::Boolean(true));
        assert_eq!(value.semantic_type(), SemanticType::Bool);
    }

    #[test]
    fn test_string_conversion() {
        let value = RuntimeValue::from_literal(&Literal::String("NEXUS".to_string()));

        assert_eq!(value, RuntimeValue::String("NEXUS".to_string()));

        assert_eq!(value.semantic_type(), SemanticType::String);
    }

    #[test]
    fn test_runtime_value_display() {
        assert_eq!(RuntimeValue::Integer(42).to_string(), "42");
        assert_eq!(RuntimeValue::Float(3.5).to_string(), "3.5");
        assert_eq!(RuntimeValue::Boolean(true).to_string(), "true");

        assert_eq!(
            RuntimeValue::String("Hello".to_string()).to_string(),
            "Hello"
        );
    }
}
