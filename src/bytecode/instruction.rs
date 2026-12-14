use crate::lexer::token::Literal;
use crate::parser::ast::{ BinaryOp, NodeId, Span, UnaryOp };
use crate::semantic::types::SemanticType;

use super::program::SlotId;

/// The position of an instruction in the bytecode instruction sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstructionIndex(pub usize);

/// Connects a bytecode instruction to the IR and AST instructions
/// from which it originated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BytecodeSource {
    /// Position of the originating instruction in the IR program.
    pub ir_instruction_index: usize,

    /// Original AST node.
    pub node_id: NodeId,

    /// Original source-code location.
    pub span: Span,
}

/// An executable operation supported by the NEXUS virtual machine.
#[derive(Debug, Clone, PartialEq)]
pub enum Opcode {
    /// Push a constant value onto the operand stack.
    PushConstant(Literal),

    /// Push the value stored in a slot onto the operand stack.
    LoadSlot(SlotId),

    /// Pop a value and store it in a slot.
    StoreSlot(SlotId),

    /// Apply a unary operation to the top stack value.
    Unary {
        operator: UnaryOp,
        operand_type: SemanticType,
    },

    /// Pop two values, apply a binary operation, and push the result.
    Binary {
        operator: BinaryOp,
        left_type: SemanticType,
        right_type: SemanticType,
    },

    /// Print the top stack value.
    Print {
        value_type: SemanticType,
    },

    /// Unconditional control-flow transfer.
    Jump {
        target: InstructionIndex,
    },

    /// Pop a Boolean value and jump if it is false.
    JumpIfFalse {
        target: InstructionIndex,
    },
}

/// A bytecode operation together with its original source information.
#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeInstruction {
    pub opcode: Opcode,
    pub source: BytecodeSource,
}
