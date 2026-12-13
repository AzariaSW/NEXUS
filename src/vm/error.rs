use std::fmt;

use crate::bytecode::instruction::BytecodeSource;

/// An error encountered while executing NEXUS bytecode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    /// Description of the runtime failure.
    pub message: String,

    /// Index of the bytecode instruction that caused the error.
    pub instruction_index: usize,

    /// Original source information associated with the instruction.
    pub source: BytecodeSource,
}

impl RuntimeError {
    pub fn new(
        message: impl Into<String>,
        instruction_index: usize,
        source: BytecodeSource,
    ) -> Self {
        Self {
            message: message.into(),
            instruction_index,
            source,
        }
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Runtime error at instruction {} (line {}, column {}): {}",
            self.instruction_index,
            self.source.span.start.line,
            self.source.span.start.column,
            self.message
        )
    }
}

impl std::error::Error for RuntimeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ast::{NodeId, Position, Span};

    fn test_source() -> BytecodeSource {
        BytecodeSource {
            ir_instruction_index: 5,
            node_id: NodeId(12),
            span: Span {
                start: Position { line: 3, column: 5 },
                end: Position {
                    line: 3,
                    column: 12,
                },
            },
        }
    }

    #[test]
    fn test_error_preserves_instruction_and_source() {
        let source = test_source();

        let error = RuntimeError::new("Division by zero", 8, source);

        assert_eq!(error.message, "Division by zero");
        assert_eq!(error.instruction_index, 8);
        assert_eq!(error.source, source);
    }

    #[test]
    fn test_error_display_includes_location() {
        let error = RuntimeError::new("Division by zero", 8, test_source());

        let message = error.to_string();

        assert!(message.contains("instruction 8"));
        assert!(message.contains("line 3, column 5"));
        assert!(message.contains("Division by zero"));
    }
}
