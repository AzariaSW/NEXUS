use std::collections::{ HashMap, VecDeque };

use crate::ir::operand::TempId;
use crate::semantic::symbol_table::SymbolId;
use crate::semantic::types::SemanticType;

use super::instruction::{ InstructionIndex, Opcode };
use super::program::{ BytecodeProgram, SlotId, SlotKind };
use super::validation_error::BytecodeValidationError;

pub struct BytecodeValidator;

impl BytecodeValidator {
    /// Runs all bytecode validation checks and returns every detected error.
    pub fn validate(program: &BytecodeProgram) -> Vec<BytecodeValidationError> {
        let mut errors = Vec::new();

        errors.extend(Self::validate_slots(program));
        errors.extend(Self::validate_jump_targets(program));
        errors.extend(Self::validate_instruction_slots(program));
        errors.extend(Self::validate_stack_types(program));

        errors
    }
    /// Validates the integrity of all bytecode storage slots.
    pub fn validate_slots(program: &BytecodeProgram) -> Vec<BytecodeValidationError> {
        let mut errors = Vec::new();

        let mut expected_variables: HashMap<SymbolId, SlotId> = HashMap::new();

        let mut expected_temporaries: HashMap<TempId, SlotId> = HashMap::new();

        // 1. Validate slot IDs and collect the expected mappings.
        for (index, slot) in program.slots.iter().enumerate() {
            let expected_id = SlotId(index as u32);

            if slot.id != expected_id {
                errors.push(
                    BytecodeValidationError::new(
                        format!(
                            "Slot at vector index {} has ID {:?}; expected {:?}.",
                            index,
                            slot.id,
                            expected_id
                        ),
                        None,
                        None
                    )
                );
            }

            match slot.kind {
                SlotKind::Variable(symbol_id) => {
                    if expected_variables.contains_key(&symbol_id) {
                        errors.push(
                            BytecodeValidationError::new(
                                format!("Variable {:?} is assigned to multiple slots.", symbol_id),
                                None,
                                None
                            )
                        );
                    } else {
                        expected_variables.insert(symbol_id, slot.id);
                    }
                }

                SlotKind::Temporary(temp_id) => {
                    if expected_temporaries.contains_key(&temp_id) {
                        errors.push(
                            BytecodeValidationError::new(
                                format!("Temporary {:?} is assigned to multiple slots.", temp_id),
                                None,
                                None
                            )
                        );
                    } else {
                        expected_temporaries.insert(temp_id, slot.id);
                    }
                }
            }
        }

        // 2. Check the variable-to-slot mapping.
        for (symbol_id, slot_id) in &program.variable_slots {
            match program.get_slot(*slot_id) {
                Some(slot) => {
                    if slot.kind != SlotKind::Variable(*symbol_id) {
                        errors.push(
                            BytecodeValidationError::new(
                                format!(
                                    "Variable mapping for {:?} points to a slot \
                                 belonging to a different value.",
                                    symbol_id
                                ),
                                None,
                                None
                            )
                        );
                    }
                }

                None => {
                    errors.push(
                        BytecodeValidationError::new(
                            format!(
                                "Variable {:?} references invalid slot {:?}.",
                                symbol_id,
                                slot_id
                            ),
                            None,
                            None
                        )
                    );
                }
            }
        }

        // 3. Check the temporary-to-slot mapping.
        for (temp_id, slot_id) in &program.temporary_slots {
            match program.get_slot(*slot_id) {
                Some(slot) => {
                    if slot.kind != SlotKind::Temporary(*temp_id) {
                        errors.push(
                            BytecodeValidationError::new(
                                format!(
                                    "Temporary mapping for {:?} points to a \
                                 slot belonging to a different value.",
                                    temp_id
                                ),
                                None,
                                None
                            )
                        );
                    }
                }

                None => {
                    errors.push(
                        BytecodeValidationError::new(
                            format!(
                                "Temporary {:?} references invalid slot {:?}.",
                                temp_id,
                                slot_id
                            ),
                            None,
                            None
                        )
                    );
                }
            }
        }

        // 4. Check that every slot has a corresponding mapping.
        if program.variable_slots != expected_variables {
            errors.push(
                BytecodeValidationError::new(
                    "Variable slot mappings do not match slot metadata.",
                    None,
                    None
                )
            );
        }

        if program.temporary_slots != expected_temporaries {
            errors.push(
                BytecodeValidationError::new(
                    "Temporary slot mappings do not match slot metadata.",
                    None,
                    None
                )
            );
        }

        errors
    }

    /// Validates all jump destinations in the bytecode program.
    pub fn validate_jump_targets(program: &BytecodeProgram) -> Vec<BytecodeValidationError> {
        let mut errors = Vec::new();

        let instruction_count = program.instructions.len();

        for (index, instruction) in program.instructions.iter().enumerate() {
            let target = match &instruction.opcode {
                Opcode::Jump { target } | Opcode::JumpIfFalse { target } => Some(*target),

                _ => None,
            };

            if let Some(InstructionIndex(target_index)) = target {
                // The end position is valid: reaching it terminates execution.
                if target_index > instruction_count {
                    errors.push(
                        BytecodeValidationError::new(
                            format!(
                                "Jump target {} is outside the valid range 0..={}.",
                                target_index,
                                instruction_count
                            ),
                            Some(index),
                            Some(instruction.source)
                        )
                    );
                }
            }
        }

        errors
    }

    /// Validates slot references used by bytecode instructions.
    pub fn validate_instruction_slots(program: &BytecodeProgram) -> Vec<BytecodeValidationError> {
        let mut errors = Vec::new();

        for (index, instruction) in program.instructions.iter().enumerate() {
            let slot_id = match &instruction.opcode {
                Opcode::LoadSlot(slot_id) | Opcode::StoreSlot(slot_id) => Some(*slot_id),

                _ => None,
            };

            if let Some(slot_id) = slot_id {
                if program.get_slot(slot_id).is_none() {
                    errors.push(
                        BytecodeValidationError::new(
                            format!("Instruction references invalid slot {:?}.", slot_id),
                            Some(index),
                            Some(instruction.source)
                        )
                    );
                }
            }
        }

        errors
    }

    /// Validates the types of values flowing through the bytecode stack.

    pub fn validate_stack_types(program: &BytecodeProgram) -> Vec<BytecodeValidationError> {
        let mut errors = Vec::new();

        let instruction_count = program.instructions.len();

        // Each entry represents the expected stack types before
        // executing the corresponding instruction.
        // The final entry represents the state at program termination.
        let mut stack_types: Vec<Option<Vec<SemanticType>>> = vec![None; instruction_count + 1];

        let mut join_error_reported = vec![false; instruction_count + 1];

        let mut worklist = VecDeque::new();

        // Execution starts with an empty stack.
        stack_types[0] = Some(Vec::new());
        worklist.push_back(0);

        while let Some(index) = worklist.pop_front() {
            // Read the current stack state.
            let mut stack = match &stack_types[index] {
                Some(stack) => stack.clone(),
                None => {
                    continue;
                }
            };

            // Reaching the end of the instruction sequence means
            // the program has terminated.
            if index == instruction_count {
                if !stack.is_empty() {
                    errors.push(
                        BytecodeValidationError::new(
                            format!(
                                "Program terminates with {} value(s) left on the stack.",
                                stack.len()
                            ),
                            None,
                            None
                        )
                    );
                }

                continue;
            }

            let instruction = &program.instructions[index];
            let mut valid = true;

            match &instruction.opcode {
                Opcode::PushConstant(literal) => {
                    stack.push(SemanticType::from_literal(literal));
                }

                Opcode::LoadSlot(slot_id) =>
                    match program.get_slot(*slot_id) {
                        Some(slot) => stack.push(slot.ty),

                        None => {
                            valid = false;
                        }
                    }

                Opcode::StoreSlot(slot_id) =>
                    match stack.pop() {
                        Some(value_type) =>
                            match program.get_slot(*slot_id) {
                                Some(slot) if slot.ty == value_type => {}

                                Some(slot) => {
                                    errors.push(
                                        BytecodeValidationError::new(
                                            format!(
                                                "Store type mismatch: slot {:?} expects {:?}, but stack contains {:?}.",
                                                slot_id,
                                                slot.ty,
                                                value_type
                                            ),
                                            Some(index),
                                            Some(instruction.source)
                                        )
                                    );
                                    valid = false;
                                }

                                None => {
                                    valid = false;
                                }
                            }

                        None => {
                            errors.push(
                                BytecodeValidationError::new(
                                    "Stack underflow during StoreSlot.",
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        }
                    }

                Opcode::Unary { operator, operand_type } =>
                    match stack.pop() {
                        Some(actual_type) => {
                            if actual_type != *operand_type {
                                errors.push(
                                    BytecodeValidationError::new(
                                        format!(
                                            "Unary operand type mismatch: expected {:?}, found {:?}.",
                                            operand_type,
                                            actual_type
                                        ),
                                        Some(index),
                                        Some(instruction.source)
                                    )
                                );
                                valid = false;
                            } else {
                                match actual_type.unary_result(*operator) {
                                    Ok(result_type) => stack.push(result_type),

                                    Err(error) => {
                                        errors.push(
                                            BytecodeValidationError::new(
                                                error.to_string(),
                                                Some(index),
                                                Some(instruction.source)
                                            )
                                        );
                                        valid = false;
                                    }
                                }
                            }
                        }

                        None => {
                            errors.push(
                                BytecodeValidationError::new(
                                    "Stack underflow during Unary operation.",
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        }
                    }

                Opcode::Binary {
                    operator,
                    left_type: expected_left,
                    right_type: expected_right,
                } => {
                    if stack.len() < 2 {
                        errors.push(
                            BytecodeValidationError::new(
                                "Stack underflow during Binary operation.",
                                Some(index),
                                Some(instruction.source)
                            )
                        );
                        valid = false;
                    } else {
                        let right_type = stack.pop().unwrap();
                        let left_type = stack.pop().unwrap();

                        if left_type != *expected_left || right_type != *expected_right {
                            errors.push(
                                BytecodeValidationError::new(
                                    format!(
                                        "Binary operand type mismatch: instruction expects {:?} and {:?}, but found {:?} and {:?}.",
                                        expected_left,
                                        expected_right,
                                        left_type,
                                        right_type
                                    ),
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        } else {
                            match left_type.binary_result(*operator, right_type) {
                                Ok(result_type) => stack.push(result_type),

                                Err(error) => {
                                    errors.push(
                                        BytecodeValidationError::new(
                                            error.to_string(),
                                            Some(index),
                                            Some(instruction.source)
                                        )
                                    );
                                    valid = false;
                                }
                            }
                        }
                    }
                }

                Opcode::Print { value_type } =>
                    match stack.pop() {
                        Some(actual_type) if actual_type == *value_type => {}

                        Some(actual_type) => {
                            errors.push(
                                BytecodeValidationError::new(
                                    format!(
                                        "Print type mismatch: expected {:?}, found {:?}.",
                                        value_type,
                                        actual_type
                                    ),
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        }

                        None => {
                            errors.push(
                                BytecodeValidationError::new(
                                    "Stack underflow during Print.",
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        }
                    }

                Opcode::Jump { .. } => {}

                Opcode::JumpIfFalse { .. } =>
                    match stack.pop() {
                        Some(SemanticType::Bool) => {}

                        Some(actual_type) => {
                            errors.push(
                                BytecodeValidationError::new(
                                    format!(
                                        "Conditional jump requires Bool, but found {:?}.",
                                        actual_type
                                    ),
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        }

                        None => {
                            errors.push(
                                BytecodeValidationError::new(
                                    "Stack underflow during JumpIfFalse.",
                                    Some(index),
                                    Some(instruction.source)
                                )
                            );
                            valid = false;
                        }
                    }
            }

            // Do not propagate a stack state produced by an invalid instruction.
            if !valid {
                continue;
            }

            let mut successors = Vec::new();

            match &instruction.opcode {
                Opcode::Jump { target } => {
                    successors.push(target.0);
                }

                Opcode::JumpIfFalse { target } => {
                    successors.push(target.0);
                    successors.push(index + 1);
                }

                _ => {
                    successors.push(index + 1);
                }
            }

            for successor in successors {
                // Invalid jump destinations are handled by the jump validator.
                if successor > instruction_count {
                    continue;
                }

                match &stack_types[successor] {
                    None => {
                        stack_types[successor] = Some(stack.clone());
                        worklist.push_back(successor);
                    }

                    Some(existing_stack) if *existing_stack != stack => {
                        if !join_error_reported[successor] {
                            let source = program.instructions
                                .get(successor)
                                .map(|instruction| instruction.source);

                            errors.push(
                                BytecodeValidationError::new(
                                    format!(
                                        "Inconsistent stack types at instruction {}: one control-flow path provides {:?}, another provides {:?}.",
                                        successor,
                                        existing_stack,
                                        stack
                                    ),
                                    if successor < instruction_count {
                                        Some(successor)
                                    } else {
                                        None
                                    },
                                    source
                                )
                            );

                            join_error_reported[successor] = true;
                        }
                    }

                    _ => {}
                }
            }
        }

        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ir::operand::TempId;
    use crate::lexer::token::Literal;
    use crate::parser::ast::BinaryOp;
    use crate::semantic::types::SemanticType;

    use super::super::instruction::{
        BytecodeInstruction,
        BytecodeSource,
        InstructionIndex,
        Opcode,
    };
    use super::super::program::{ BytecodeProgram, Slot, SlotId, SlotKind };

    #[test]
    fn test_valid_slot_mappings() {
        let symbol = SymbolId(1);
        let temp = TempId(2);

        let mut program = BytecodeProgram::default();

        program.slots = vec![
            Slot {
                id: SlotId(0),
                kind: SlotKind::Variable(symbol),
                ty: SemanticType::Int,
            },
            Slot {
                id: SlotId(1),
                kind: SlotKind::Temporary(temp),
                ty: SemanticType::Float,
            }
        ];

        program.variable_slots.insert(symbol, SlotId(0));
        program.temporary_slots.insert(temp, SlotId(1));

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_invalid_slot_id_is_detected() {
        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(5),
            kind: SlotKind::Variable(SymbolId(1)),
            ty: SemanticType::Int,
        });

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(!errors.is_empty());
    }

    #[test]
    fn test_invalid_variable_mapping_is_detected() {
        let symbol = SymbolId(1);

        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Variable(SymbolId(2)),
            ty: SemanticType::Int,
        });

        program.variable_slots.insert(symbol, SlotId(0));

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(!errors.is_empty());
    }

    #[test]
    fn test_missing_variable_mapping_is_detected() {
        let symbol = SymbolId(1);

        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Variable(symbol),
            ty: SemanticType::Int,
        });

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(!errors.is_empty());
    }

    #[test]
    fn test_invalid_temporary_mapping_is_detected() {
        let temp = TempId(3);

        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Temporary(TempId(4)),
            ty: SemanticType::Float,
        });

        program.temporary_slots.insert(temp, SlotId(0));

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(!errors.is_empty());
    }

    #[test]
    fn test_missing_temporary_mapping_is_detected() {
        let temp = TempId(3);

        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Temporary(temp),
            ty: SemanticType::Float,
        });

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(!errors.is_empty());
    }

    #[test]
    fn test_duplicate_variable_slots_are_detected() {
        let symbol = SymbolId(1);

        let mut program = BytecodeProgram::default();

        program.slots = vec![
            Slot {
                id: SlotId(0),
                kind: SlotKind::Variable(symbol),
                ty: SemanticType::Int,
            },
            Slot {
                id: SlotId(1),
                kind: SlotKind::Variable(symbol),
                ty: SemanticType::Int,
            }
        ];

        program.variable_slots.insert(symbol, SlotId(0));

        let errors = BytecodeValidator::validate_slots(&program);

        assert!(!errors.is_empty());
    }

    fn make_instruction(opcode: Opcode) -> BytecodeInstruction {
        use crate::parser::ast::{ NodeId, Position, Span };

        BytecodeInstruction {
            opcode,
            source: BytecodeSource {
                ir_instruction_index: 0,
                node_id: NodeId(0),
                span: Span::new(Position { line: 1, column: 1 }, Position { line: 1, column: 2 }),
            },
        }
    }

    #[test]
    fn test_valid_forward_jump() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(
            make_instruction(Opcode::Jump {
                target: InstructionIndex(1),
            })
        );

        program.instructions.push(
            make_instruction(Opcode::Print {
                value_type: SemanticType::Int,
            })
        );

        let errors = BytecodeValidator::validate_jump_targets(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_jump_to_end_of_program_is_valid() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(
            make_instruction(Opcode::Jump {
                target: InstructionIndex(1),
            })
        );

        let errors = BytecodeValidator::validate_jump_targets(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_jump_beyond_program_is_invalid() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(
            make_instruction(Opcode::Jump {
                target: InstructionIndex(2),
            })
        );

        let errors = BytecodeValidator::validate_jump_targets(&program);

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_conditional_jump_beyond_program_is_invalid() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(
            make_instruction(Opcode::JumpIfFalse {
                target: InstructionIndex(10),
            })
        );

        let errors = BytecodeValidator::validate_jump_targets(&program);

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_invalid_slot_reference_is_detected() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(make_instruction(Opcode::LoadSlot(SlotId(10))));

        let errors = BytecodeValidator::validate_instruction_slots(&program);

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_valid_slot_reference_is_accepted() {
        let mut program = BytecodeProgram::default();

        let symbol = SymbolId(1);

        program.slots.push(super::super::program::Slot {
            id: SlotId(0),
            kind: SlotKind::Variable(symbol),
            ty: SemanticType::Int,
        });

        program.variable_slots.insert(symbol, SlotId(0));

        program.instructions.push(make_instruction(Opcode::LoadSlot(SlotId(0))));

        let errors = BytecodeValidator::validate_instruction_slots(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_valid_integer_binary_operation() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::PushConstant(Literal::Integer(20))),
                make_instruction(Opcode::Binary {
                    operator: BinaryOp::Add,
                    left_type: SemanticType::Int,
                    right_type: SemanticType::Int,
                }),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_store_slot_type_mismatch() {
        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Variable(SymbolId(1)),
            ty: SemanticType::Int,
        });

        program.instructions = vec![
            make_instruction(Opcode::PushConstant(Literal::String("hello".into()))),
            make_instruction(Opcode::StoreSlot(SlotId(0)))
        ];

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("Store type mismatch"));
    }

    #[test]
    fn test_valid_mixed_type_string_concatenation() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::String("value=".into()))),
                make_instruction(Opcode::PushConstant(Literal::Integer(42))),
                make_instruction(Opcode::Binary {
                    operator: BinaryOp::Add,
                    left_type: SemanticType::String,
                    right_type: SemanticType::Int,
                }),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::String,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);
        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_binary_operand_type_mismatch() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::PushConstant(Literal::Boolean(true))),
                make_instruction(Opcode::Binary {
                    operator: BinaryOp::Add,
                    left_type: SemanticType::Int,
                    right_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("Binary operand type mismatch"));
    }

    #[test]
    fn test_invalid_unary_operation_type() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::String("hello".into()))),
                make_instruction(Opcode::Unary {
                    operator: crate::parser::ast::UnaryOp::Negate,
                    operand_type: SemanticType::String,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_print_type_mismatch() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Boolean(true))),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("Print type mismatch"));
    }

    #[test]
    fn test_conditional_jump_requires_boolean() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::JumpIfFalse {
                    target: InstructionIndex(2),
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("requires Bool"));
    }

    #[test]
    fn test_valid_stack_types_at_branch_join() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Boolean(true))),
                make_instruction(Opcode::JumpIfFalse {
                    target: InstructionIndex(4),
                }),
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::Jump {
                    target: InstructionIndex(5),
                }),
                make_instruction(Opcode::PushConstant(Literal::Integer(20))),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_inconsistent_stack_types_at_branch_join() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Boolean(true))),
                make_instruction(Opcode::JumpIfFalse {
                    target: InstructionIndex(4),
                }),
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::Jump {
                    target: InstructionIndex(5),
                }),
                make_instruction(Opcode::PushConstant(Literal::String("hello".into()))),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(
            errors.iter().any(|error| error.message.contains("Inconsistent stack types")),
            "{errors:#?}"
        );
    }

    #[test]
    fn test_valid_stack_types_in_loop() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Boolean(true))),
                make_instruction(Opcode::JumpIfFalse {
                    target: InstructionIndex(3),
                }),
                make_instruction(Opcode::Jump {
                    target: InstructionIndex(0),
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_inconsistent_stack_types_in_loop() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Boolean(true))),
                make_instruction(Opcode::JumpIfFalse {
                    target: InstructionIndex(4),
                }),
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::Jump {
                    target: InstructionIndex(0),
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(
            errors.iter().any(|error| error.message.contains("Inconsistent stack types")),
            "{errors:#?}"
        );
    }

    #[test]
    fn test_rejects_non_empty_stack_at_program_end() {
        let program = BytecodeProgram {
            instructions: vec![make_instruction(Opcode::PushConstant(Literal::Integer(10)))],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(errors.iter().any(|error| { error.message.contains("terminates with 1 value") }));
    }

    #[test]
    fn test_accepts_empty_program() {
        let program = BytecodeProgram::default();

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_accepts_program_with_empty_terminal_stack() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_combined_validator_accepts_valid_program() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::Print {
                    value_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate(&program);

        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn test_combined_validator_rejects_invalid_jump() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::Jump {
                    target: InstructionIndex(10),
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate(&program);

        assert!(
            errors.iter().any(|error| error.message.contains("Jump target")),
            "{errors:#?}"
        );
    }

    #[test]
    fn test_combined_validator_rejects_invalid_slot() {
        let program = BytecodeProgram {
            instructions: vec![make_instruction(Opcode::LoadSlot(SlotId(10)))],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate(&program);

        assert!(
            errors.iter().any(|error| error.message.contains("invalid slot")),
            "{errors:#?}"
        );
    }

    #[test]
    fn test_combined_validator_rejects_unbalanced_stack() {
        let program = BytecodeProgram {
            instructions: vec![make_instruction(Opcode::PushConstant(Literal::Integer(10)))],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate(&program);

        assert!(
            errors.iter().any(|error| error.message.contains("terminates")),
            "{errors:#?}"
        );
    }

    #[test]
    fn test_combined_validator_does_not_duplicate_invalid_slot_errors() {
        let program = BytecodeProgram {
            instructions: vec![make_instruction(Opcode::LoadSlot(SlotId(10)))],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate(&program);

        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].message.contains("invalid slot"));
    }

    #[test]
    fn test_combined_validator_checks_unreachable_instructions() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::Jump {
                    target: InstructionIndex(2),
                }),
                make_instruction(Opcode::LoadSlot(SlotId(10)))
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate(&program);

        assert!(
            errors
                .iter()
                .any(|error| {
                    error.instruction_index == Some(1) && error.message.contains("invalid slot")
                }),
            "{errors:#?}"
        );
    }

    #[test]
    fn test_store_slot_detects_stack_underflow() {
        let program = BytecodeProgram {
            instructions: vec![make_instruction(Opcode::StoreSlot(SlotId(0)))],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].message.contains("Stack underflow"));
    }

    #[test]
    fn test_binary_detects_stack_underflow() {
        let program = BytecodeProgram {
            instructions: vec![
                make_instruction(Opcode::PushConstant(Literal::Integer(10))),
                make_instruction(Opcode::Binary {
                    operator: BinaryOp::Add,
                    left_type: SemanticType::Int,
                    right_type: SemanticType::Int,
                })
            ],
            ..Default::default()
        };

        let errors = BytecodeValidator::validate_stack_types(&program);

        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].message.contains("Stack underflow"));
    }
}
