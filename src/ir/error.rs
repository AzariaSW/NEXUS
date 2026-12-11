use crate::parser::ast::{NodeId, Span};

/// An internal error encountered while generating IR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrError {
    pub message: String,
    pub node_id: NodeId,
    pub span: Span,
}

impl IrError {
    pub fn new(message: impl Into<String>, node_id: NodeId, span: Span) -> Self {
        Self {
            message: message.into(),
            node_id,
            span,
        }
    }
}

impl std::fmt::Display for IrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "IR generation error at line {}, column {}: {}",
            self.span.start.line, self.span.start.column, self.message
        )
    }
}

impl std::error::Error for IrError {}
