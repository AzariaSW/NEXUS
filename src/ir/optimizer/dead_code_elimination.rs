use std::collections::HashMap;

use super::super::instruction::{InstructionKind, IrInstruction};
use super::super::operand::{Place, TempId};
use super::super::program::IrProgram;

/// Removes instructions that produce unused temporary values.
///
/// Instructions with observable effects, such as Print, are preserved.
/// Returns the number of removed instructions.
pub fn eliminate_dead_code(program: &mut IrProgram) -> usize {
    let mut use_counts: HashMap<TempId, usize> = HashMap::new();

    // First, count every temporary use in the program.
    for instruction in &program.instructions {
        for temp in temporary_uses(&instruction.kind) {
            *use_counts.entry(temp).or_insert(0) += 1;
        }
    }

    let mut removed_count = 0;

    loop {
        let mut changed = false;
        let mut retained = Vec::with_capacity(program.instructions.len());

        for instruction in program.instructions.drain(..) {
            let destination = temporary_definition(&instruction);

            let is_dead = destination
                .map(|temp| use_counts.get(&temp).copied().unwrap_or(0) == 0)
                .unwrap_or(false);

            if is_dead {
                // Removing this instruction also removes its operand uses.
                for temp in temporary_uses(&instruction.kind) {
                    if let Some(count) = use_counts.get_mut(&temp) {
                        *count -= 1;
                    }
                }

                removed_count += 1;
                changed = true;
            } else {
                retained.push(instruction);
            }
        }

        program.instructions = retained;

        if !changed {
            break;
        }
    }

    removed_count
}

/// Returns the temporary defined by an instruction, if any.
fn temporary_definition(instruction: &IrInstruction) -> Option<TempId> {
    match &instruction.kind {
        InstructionKind::Move {
            destination: Place::Temporary(temp),
            ..
        } => Some(*temp),

        InstructionKind::Unary { destination, .. }
        | InstructionKind::Binary { destination, .. } => Some(*destination),

        // Variable assignments and instructions without a temporary
        // destination are never removed by this pass.
        _ => None,
    }
}

/// Returns every temporary read by an instruction.
fn temporary_uses(kind: &InstructionKind) -> Vec<TempId> {
    use super::super::operand::Operand;

    let mut uses = Vec::new();

    let mut collect_operand = |operand: &Operand| {
        if let Operand::Temporary(temp) = operand {
            uses.push(*temp);
        }
    };

    match kind {
        InstructionKind::Move { source, .. } => {
            collect_operand(source);
        }

        InstructionKind::Unary { operand, .. } => {
            collect_operand(operand);
        }

        InstructionKind::Binary { left, right, .. } => {
            collect_operand(left);
            collect_operand(right);
        }

        InstructionKind::Print { value } => {
            collect_operand(value);
        }

        InstructionKind::JumpIfFalse { condition, .. } => {
            collect_operand(condition);
        }

        InstructionKind::Label(_) | InstructionKind::Jump { .. } => {}
    }

    uses
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::instruction::SourceInfo;
    use crate::ir::operand::{LabelId, Operand};
    use crate::lexer::token::Literal;
    use crate::parser::ast::{BinaryOp, NodeId, Position, Span, UnaryOp};

    fn test_source() -> SourceInfo {
        SourceInfo {
            node_id: NodeId(0),
            span: Span {
                start: Position { line: 1, column: 1 },
                end: Position {
                    line: 1,
                    column: 10,
                },
            },
        }
    }

    fn move_constant(destination: TempId, value: i64) -> IrInstruction {
        IrInstruction {
            kind: InstructionKind::Move {
                destination: Place::Temporary(destination),
                source: Operand::Constant(Literal::Integer(value)),
            },
            source: test_source(),
        }
    }

    #[test]
    fn removes_unused_temporary_move() {
        let mut program = IrProgram::default();

        program.instructions.push(move_constant(TempId(0), 10));

        assert_eq!(eliminate_dead_code(&mut program), 1);
        assert!(program.instructions.is_empty());
    }

    #[test]
    fn removes_unused_unary_operation() {
        let mut program = IrProgram::default();

        program.instructions.push(IrInstruction {
            kind: InstructionKind::Unary {
                destination: TempId(0),
                operator: UnaryOp::Negate,
                operand: Operand::Constant(Literal::Integer(10)),
            },
            source: test_source(),
        });

        assert_eq!(eliminate_dead_code(&mut program), 1);
        assert!(program.instructions.is_empty());
    }

    #[test]
    fn removes_unused_binary_operation() {
        let mut program = IrProgram::default();

        program.instructions.push(IrInstruction {
            kind: InstructionKind::Binary {
                destination: TempId(0),
                left: Operand::Constant(Literal::Integer(10)),
                operator: BinaryOp::Add,
                right: Operand::Constant(Literal::Integer(5)),
            },
            source: test_source(),
        });

        assert_eq!(eliminate_dead_code(&mut program), 1);
        assert!(program.instructions.is_empty());
    }

    #[test]
    fn removes_cascading_dead_calculations() {
        let mut program = IrProgram::default();

        // t0 = 10
        program.instructions.push(move_constant(TempId(0), 10));

        // t1 = t0 + 5
        program.instructions.push(IrInstruction {
            kind: InstructionKind::Binary {
                destination: TempId(1),
                left: Operand::Temporary(TempId(0)),
                operator: BinaryOp::Add,
                right: Operand::Constant(Literal::Integer(5)),
            },
            source: test_source(),
        });

        assert_eq!(eliminate_dead_code(&mut program), 2);
        assert!(program.instructions.is_empty());
    }

    #[test]
    fn preserves_temporary_used_by_print() {
        let mut program = IrProgram::default();

        // t0 = 10
        program.instructions.push(move_constant(TempId(0), 10));

        // print t0
        program.instructions.push(IrInstruction {
            kind: InstructionKind::Print {
                value: Operand::Temporary(TempId(0)),
            },
            source: test_source(),
        });

        assert_eq!(eliminate_dead_code(&mut program), 0);
        assert_eq!(program.instructions.len(), 2);
    }

    #[test]
    fn preserves_print_instruction() {
        let mut program = IrProgram::default();

        program.instructions.push(IrInstruction {
            kind: InstructionKind::Print {
                value: Operand::Constant(Literal::Integer(42)),
            },
            source: test_source(),
        });

        assert_eq!(eliminate_dead_code(&mut program), 0);
        assert_eq!(program.instructions.len(), 1);

        assert!(matches!(
            program.instructions[0].kind,
            InstructionKind::Print { .. }
        ));
    }

    #[test]
    fn preserves_labels_and_jumps() {
        let mut program = IrProgram::default();

        program.instructions.push(IrInstruction {
            kind: InstructionKind::Jump { target: LabelId(0) },
            source: test_source(),
        });

        program.instructions.push(IrInstruction {
            kind: InstructionKind::Label(LabelId(0)),
            source: test_source(),
        });

        assert_eq!(eliminate_dead_code(&mut program), 0);
        assert_eq!(program.instructions.len(), 2);
    }
}
