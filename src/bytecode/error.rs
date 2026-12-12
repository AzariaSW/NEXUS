use crate::parser::ast::{NodeId, Span};

/// An error encountered while translating IR into bytecode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeError {
    /// Description of the generation failure.
    pub message: String,

    /// Index of the IR instruction that caused the error.
    pub ir_instruction_index: usize,

    /// AST node associated with the failing IR instruction.
    pub node_id: NodeId,

    /// Original source-code location.
    pub span: Span,
}

impl BytecodeError {
    pub fn new(
        message: impl Into<String>,
        ir_instruction_index: usize,
        node_id: NodeId,
        span: Span,
    ) -> Self {
        Self {
            message: message.into(),
            ir_instruction_index,
            node_id,
            span,
        }
    }
}

impl std::fmt::Display for BytecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Bytecode generation error at IR instruction {} (line {}, column {}): {}",
            self.ir_instruction_index, self.span.start.line, self.span.start.column, self.message
        )
    }
}

impl std::error::Error for BytecodeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ast::Position;

    #[test]
    fn test_error_preserves_source_information() {
        let node_id = NodeId(12);
        let span = Span {
            start: Position { line: 3, column: 5 },
            end: Position {
                line: 3,
                column: 12,
            },
        };

        let error = BytecodeError::new("Unknown temporary", 7, node_id, span);

        assert_eq!(error.message, "Unknown temporary");
        assert_eq!(error.ir_instruction_index, 7);
        assert_eq!(error.node_id, node_id);
        assert_eq!(error.span, span);
    }

    #[test]
    fn test_error_display_includes_location() {
        let error = BytecodeError::new(
            "Unknown label",
            4,
            NodeId(2),
            Span {
                start: Position { line: 8, column: 3 },
                end: Position { line: 8, column: 9 },
            },
        );

        let message = error.to_string();

        assert!(message.contains("IR instruction 4"));
        assert!(message.contains("line 8, column 3"));
        assert!(message.contains("Unknown label"));
    }
}
