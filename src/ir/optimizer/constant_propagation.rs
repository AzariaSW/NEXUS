use std::collections::HashMap;

use crate::lexer::token::Literal;

use super::super::instruction::InstructionKind;
use super::super::operand::{Operand, Place, TempId};
use super::super::program::IrProgram;

/// Replaces temporary operands with constants when their values
/// are known within the current basic block.
///
/// Constant values are tracked only between control-flow boundaries.
/// Returns the number of operands successfully replaced.
pub fn propagate_constants(program: &mut IrProgram) -> usize {
    let mut known_constants: HashMap<TempId, Literal> = HashMap::new();
    let mut propagated_count = 0;

    for instruction in &mut program.instructions {
        match &mut instruction.kind {
            // A label starts a new basic block.
            InstructionKind::Label(_) => {
                known_constants.clear();
            }

            InstructionKind::Move {
                destination,
                source,
            } => {
                propagate_operand(source, &known_constants, &mut propagated_count);

                // Remember a temporary's value only when it is constant.
                if let Place::Temporary(temp) = destination {
                    match source {
                        Operand::Constant(value) => {
                            known_constants.insert(*temp, value.clone());
                        }
                        _ => {
                            known_constants.remove(temp);
                        }
                    }
                }
            }

            InstructionKind::Unary {
                destination,
                operand,
                ..
            } => {
                propagate_operand(operand, &known_constants, &mut propagated_count);

                // The result is not known until constant folding evaluates it.
                known_constants.remove(&*destination);
            }

            InstructionKind::Binary {
                destination,
                left,
                right,
                ..
            } => {
                propagate_operand(left, &known_constants, &mut propagated_count);

                propagate_operand(right, &known_constants, &mut propagated_count);

                // The result is not known until constant folding evaluates it.
                known_constants.remove(&*destination);
            }

            InstructionKind::Print { value } => {
                propagate_operand(value, &known_constants, &mut propagated_count);
            }

            InstructionKind::JumpIfFalse { condition, .. } => {
                // Propagate the condition before reaching the boundary.
                propagate_operand(condition, &known_constants, &mut propagated_count);

                // Do not carry assumptions into either branch.
                known_constants.clear();
            }

            InstructionKind::Jump { .. } => {
                // Do not carry assumptions beyond an unconditional jump.
                known_constants.clear();
            }
        }
    }

    propagated_count
}

/// Replaces a temporary operand with its known constant value.
fn propagate_operand(
    operand: &mut Operand,
    known_constants: &HashMap<TempId, Literal>,
    propagated_count: &mut usize,
) {
    if let Operand::Temporary(temp) = operand {
        if let Some(value) = known_constants.get(temp) {
            *operand = Operand::Constant(value.clone());
            *propagated_count += 1;
        }
    }
}
