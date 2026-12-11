use crate::parser::ast::{BinaryOp, NodeId, Span, UnaryOp};

use super::operand::{LabelId, Operand, Place, TempId};

/// Connects an IR instruction to its original AST node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceInfo {
    pub node_id: NodeId,
    pub span: Span,
}

/// An IR instruction together with its source information.
#[derive(Debug, Clone, PartialEq)]
pub struct IrInstruction {
    pub kind: InstructionKind,
    pub source: SourceInfo,
}

/// Operations supported by the initial TAC representation.
#[derive(Debug, Clone, PartialEq)]
pub enum InstructionKind {
    /// destination = source
    Move { destination: Place, source: Operand },

    /// destination = operator operand
    Unary {
        destination: TempId,
        operator: UnaryOp,
        operand: Operand,
    },

    /// destination = left operator right
    Binary {
        destination: TempId,
        left: Operand,
        operator: BinaryOp,
        right: Operand,
    },

    /// print value
    Print { value: Operand },

    /// Marks a position in the instruction sequence.
    Label(LabelId),

    /// Unconditional jump.
    Jump { target: LabelId },

    /// Jump when condition evaluates to false.
    JumpIfFalse { condition: Operand, target: LabelId },
}
