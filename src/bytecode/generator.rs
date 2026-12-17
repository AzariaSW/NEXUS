use std::collections::HashMap;

use crate::ir::instruction::{InstructionKind, IrInstruction};
use crate::ir::operand::{LabelId, Operand, Place};
use crate::ir::program::IrProgram;
use crate::parser::ast::{NodeId, Position, Span};
use crate::semantic::analyzer::SemanticResult;
use crate::semantic::types::SemanticType;

use super::error::BytecodeError;
use super::instruction::{BytecodeInstruction, BytecodeSource, InstructionIndex, Opcode};
use super::program::{BytecodeProgram, Slot, SlotId, SlotKind};

/// Result of translating IR into bytecode.
///
/// `program` is None if any generation errors occurred.
/// This prevents incomplete bytecode from being executed.
#[derive(Debug, Clone)]
pub struct BytecodeGenerationResult {
    pub program: Option<BytecodeProgram>,
    pub errors: Vec<BytecodeError>,
}

struct PendingJump {
    instruction_index: usize,
    label_id: LabelId,
    source: BytecodeSource,
}

pub struct BytecodeGenerator {
    program: BytecodeProgram,
    errors: Vec<BytecodeError>,

    /// Maps IR labels to bytecode instruction positions.
    labels: HashMap<LabelId, InstructionIndex>,

    /// Jumps whose targets must be resolved after generation.
    pending_jumps: Vec<PendingJump>,
}

impl BytecodeGenerator {
    pub fn new() -> Self {
        Self {
            program: BytecodeProgram::default(),
            errors: Vec::new(),
            labels: HashMap::new(),
            pending_jumps: Vec::new(),
        }
    }

    /// Generates bytecode from an already validated and optimized IR program.
    pub fn generate(
        mut self,
        ir: &IrProgram,
        semantic: &SemanticResult,
    ) -> BytecodeGenerationResult {
        self.allocate_slots(ir, semantic);

        for (index, instruction) in ir.instructions.iter().enumerate() {
            self.translate_instruction(index, instruction, ir, semantic);
        }

        self.resolve_jumps();

        let program = if self.errors.is_empty() {
            Some(self.program)
        } else {
            None
        };

        BytecodeGenerationResult {
            program,
            errors: self.errors,
        }
    }

    /// Assigns deterministic slots to variables and TAC temporaries.
    ///
    /// Variables are allocated in SymbolId order.
    /// Temporaries are allocated in TempId order.
    fn allocate_slots(&mut self, ir: &IrProgram, semantic: &SemanticResult) {
        let mut symbols = semantic.symbols.iter().collect::<Vec<_>>();
        symbols.sort_by_key(|symbol| symbol.id.0);

        for symbol in symbols {
            let Some(slot_id) = self.next_slot_id() else {
                self.errors.push(Self::allocation_error(
                    "Storage slot limit exceeded while allocating variables",
                ));
                return;
            };

            self.program.slots.push(Slot {
                id: slot_id,
                kind: SlotKind::Variable(symbol.id),
                ty: symbol.ty,
            });

            self.program.variable_slots.insert(symbol.id, slot_id);
        }

        let mut temporaries = ir.temporary_types.iter().collect::<Vec<_>>();
        temporaries.sort_by_key(|(temp_id, _)| temp_id.0);

        for (temp_id, ty) in temporaries {
            let Some(slot_id) = self.next_slot_id() else {
                self.errors.push(Self::allocation_error(
                    "Storage slot limit exceeded while allocating temporaries",
                ));
                return;
            };

            self.program.slots.push(Slot {
                id: slot_id,
                kind: SlotKind::Temporary(*temp_id),
                ty: *ty,
            });

            self.program.temporary_slots.insert(*temp_id, slot_id);
        }
    }

    fn next_slot_id(&self) -> Option<SlotId> {
        u32::try_from(self.program.slots.len()).ok().map(SlotId)
    }

    fn allocation_error(message: &str) -> BytecodeError {
        BytecodeError::new(
            message,
            0,
            NodeId(0),
            Span {
                start: Position { line: 1, column: 1 },
                end: Position { line: 1, column: 1 },
            },
        )
    }

    fn source_info(instruction_index: usize, instruction: &IrInstruction) -> BytecodeSource {
        BytecodeSource {
            ir_instruction_index: instruction_index,
            node_id: instruction.source.node_id,
            span: instruction.source.span,
        }
    }

    fn report_error(
        &mut self,
        instruction_index: usize,
        instruction: &IrInstruction,
        message: impl Into<String>,
    ) {
        self.errors.push(BytecodeError::new(
            message,
            instruction_index,
            instruction.source.node_id,
            instruction.source.span,
        ));
    }

    fn emit(
        &mut self,
        opcodes: Vec<Opcode>,
        instruction_index: usize,
        instruction: &IrInstruction,
    ) {
        let source = Self::source_info(instruction_index, instruction);

        for opcode in opcodes {
            self.program
                .instructions
                .push(BytecodeInstruction { opcode, source });
        }
    }

    fn translate_instruction(
        &mut self,
        index: usize,
        instruction: &IrInstruction,
        ir: &IrProgram,
        semantic: &SemanticResult,
    ) {
        match &instruction.kind {
            InstructionKind::Move {
                destination,
                source,
            } => {
                let destination_type = self.place_type(*destination, ir, semantic);
                let source_type = self.operand_type(source, ir, semantic);

                let (Some(destination_type), Some(source_type)) = (destination_type, source_type)
                else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not determine the type of a move operand",
                    );
                    return;
                };

                if destination_type != source_type {
                    self.report_error(
                        index,
                        instruction,
                        format!(
                            "Move type mismatch: destination is {:?}, source is {:?}",
                            destination_type, source_type
                        ),
                    );
                    return;
                }

                let Some(load) = self.load_operand(source) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not find a storage slot for the move source",
                    );
                    return;
                };

                let Some(store) = self.store_place(*destination) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not find a storage slot for the move destination",
                    );
                    return;
                };

                self.emit(vec![load, store], index, instruction);
            }

            InstructionKind::Unary {
                destination,
                operator,
                operand,
            } => {
                let Some(operand_type) = self.operand_type(operand, ir, semantic) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not determine the unary operand type",
                    );
                    return;
                };

                let Some(destination_type) = ir.temporary_types.get(destination).copied() else {
                    self.report_error(
                        index,
                        instruction,
                        format!("Missing type for temporary {:?}", destination),
                    );
                    return;
                };

                let result_type = match operand_type.unary_result(*operator) {
                    Ok(ty) => ty,
                    Err(error) => {
                        self.report_error(index, instruction, error.to_string());
                        return;
                    }
                };

                if result_type != destination_type {
                    self.report_error(
                        index,
                        instruction,
                        "Unary operation result type does not match destination type",
                    );
                    return;
                }

                let Some(load) = self.load_operand(operand) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not find a storage slot for the unary operand",
                    );
                    return;
                };

                let Some(store) = self.store_place(Place::Temporary(*destination)) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not find a storage slot for the unary destination",
                    );
                    return;
                };

                self.emit(
                    vec![
                        load,
                        Opcode::Unary {
                            operator: *operator,
                            operand_type,
                        },
                        store,
                    ],
                    index,
                    instruction,
                );
            }

            InstructionKind::Binary {
                destination,
                left,
                operator,
                right,
            } => {
                let left_type = self.operand_type(left, ir, semantic);
                let right_type = self.operand_type(right, ir, semantic);

                let (Some(left_type), Some(right_type)) = (left_type, right_type) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not determine the binary operand types",
                    );
                    return;
                };

                let Some(destination_type) = ir.temporary_types.get(destination).copied() else {
                    self.report_error(
                        index,
                        instruction,
                        format!("Missing type for temporary {:?}", destination),
                    );
                    return;
                };

                let result_type = match left_type.binary_result(*operator, right_type) {
                    Ok(ty) => ty,
                    Err(error) => {
                        self.report_error(index, instruction, error.to_string());
                        return;
                    }
                };

                if result_type != destination_type {
                    self.report_error(
                        index,
                        instruction,
                        "Binary operation result type does not match destination type",
                    );
                    return;
                }

                let (Some(load_left), Some(load_right), Some(store)) = (
                    self.load_operand(left),
                    self.load_operand(right),
                    self.store_place(Place::Temporary(*destination)),
                ) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not resolve a storage slot for a binary operation",
                    );
                    return;
                };

                self.emit(
                    vec![
                        load_left,
                        load_right,
                        Opcode::Binary {
                            operator: *operator,
                            left_type,
                            right_type,
                        },
                        store,
                    ],
                    index,
                    instruction,
                );
            }

            InstructionKind::Print { value } => {
                let Some(value_type) = self.operand_type(value, ir, semantic) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not determine the type of the printed value",
                    );
                    return;
                };

                let Some(load) = self.load_operand(value) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not find a storage slot for the printed value",
                    );
                    return;
                };

                self.emit(vec![load, Opcode::Print { value_type }], index, instruction);
            }

            InstructionKind::Label(label_id) => {
                let target = InstructionIndex(self.program.instructions.len());

                if self.labels.insert(*label_id, target).is_some() {
                    self.report_error(
                        index,
                        instruction,
                        format!("Duplicate IR label {:?}", label_id),
                    );
                }
            }

            InstructionKind::Jump { target } => {
                let instruction_index = self.program.instructions.len();

                self.emit(
                    vec![Opcode::Jump {
                        target: InstructionIndex(usize::MAX),
                    }],
                    index,
                    instruction,
                );

                self.pending_jumps.push(PendingJump {
                    instruction_index,
                    source: Self::source_info(index, instruction),
                    label_id: *target,
                });
            }

            InstructionKind::JumpIfFalse { condition, target } => {
                let Some(condition_type) = self.operand_type(condition, ir, semantic) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not determine the conditional jump type",
                    );
                    return;
                };

                if condition_type != SemanticType::Bool {
                    self.report_error(
                        index,
                        instruction,
                        "Conditional jump requires a Boolean condition",
                    );
                    return;
                }

                let Some(load) = self.load_operand(condition) else {
                    self.report_error(
                        index,
                        instruction,
                        "Could not find a storage slot for the jump condition",
                    );
                    return;
                };

                let jump_index = self.program.instructions.len() + 1;

                self.emit(
                    vec![
                        load,
                        Opcode::JumpIfFalse {
                            target: InstructionIndex(usize::MAX),
                        },
                    ],
                    index,
                    instruction,
                );

                self.pending_jumps.push(PendingJump {
                    instruction_index: jump_index,
                    label_id: *target,
                    source: Self::source_info(index, instruction),
                });
            }
        }
    }

    fn load_operand(&self, operand: &Operand) -> Option<Opcode> {
        match operand {
            Operand::Constant(value) => Some(Opcode::PushConstant(value.clone())),

            Operand::Variable(symbol_id) => self
                .program
                .slot_for_symbol(*symbol_id)
                .map(Opcode::LoadSlot),

            Operand::Temporary(temp_id) => {
                self.program.slot_for_temp(*temp_id).map(Opcode::LoadSlot)
            }
        }
    }

    fn store_place(&self, place: Place) -> Option<Opcode> {
        match place {
            Place::Variable(symbol_id) => self
                .program
                .slot_for_symbol(symbol_id)
                .map(Opcode::StoreSlot),

            Place::Temporary(temp_id) => self.program.slot_for_temp(temp_id).map(Opcode::StoreSlot),
        }
    }

    fn operand_type(
        &self,
        operand: &Operand,
        ir: &IrProgram,
        semantic: &SemanticResult,
    ) -> Option<SemanticType> {
        match operand {
            Operand::Constant(literal) => Some(SemanticType::from_literal(literal)),

            Operand::Variable(symbol_id) => semantic
                .symbols
                .iter()
                .find(|symbol| symbol.id == *symbol_id)
                .map(|symbol| symbol.ty),

            Operand::Temporary(temp_id) => ir.temporary_types.get(temp_id).copied(),
        }
    }

    fn place_type(
        &self,
        place: Place,
        ir: &IrProgram,
        semantic: &SemanticResult,
    ) -> Option<SemanticType> {
        match place {
            Place::Variable(symbol_id) => semantic
                .symbols
                .iter()
                .find(|symbol| symbol.id == symbol_id)
                .map(|symbol| symbol.ty),

            Place::Temporary(temp_id) => ir.temporary_types.get(&temp_id).copied(),
        }
    }

    /// Resolves forward and backward jumps after all labels are known.
    fn resolve_jumps(&mut self) {
        for pending in &self.pending_jumps {
            let Some(target) = self.labels.get(&pending.label_id).copied() else {
                self.errors.push(BytecodeError::new(
                    format!("Unresolved IR label {:?}", pending.label_id),
                    pending.source.ir_instruction_index,
                    pending.source.node_id,
                    pending.source.span,
                ));
                continue;
            };

            let Some(instruction) = self.program.instructions.get_mut(pending.instruction_index)
            else {
                self.errors.push(BytecodeError::new(
                    "Internal bytecode jump index is invalid",
                    pending.source.ir_instruction_index,
                    pending.source.node_id,
                    pending.source.span,
                ));
                continue;
            };

            match &mut instruction.opcode {
                Opcode::Jump {
                    target: jump_target,
                }
                | Opcode::JumpIfFalse {
                    target: jump_target,
                } => {
                    *jump_target = target;
                }

                _ => {
                    self.errors.push(BytecodeError::new(
                        "Pending jump does not point to a jump instruction",
                        pending.source.ir_instruction_index,
                        pending.source.node_id,
                        pending.source.span,
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::bytecode::validator::BytecodeValidator;
    use crate::ir::instruction::{InstructionKind, IrInstruction, SourceInfo};
    use crate::ir::operand::{LabelId, Operand, Place, TempId};
    use crate::lexer::token::Literal;
    use crate::parser::ast::{NodeId, Position, Program, Span};
    use crate::semantic::analyzer::Analyzer;

    fn test_source() -> SourceInfo {
        SourceInfo {
            node_id: NodeId(42),
            span: Span::new(
                Position { line: 2, column: 3 },
                Position {
                    line: 2,
                    column: 12,
                },
            ),
        }
    }

    fn ir_instruction(kind: InstructionKind) -> IrInstruction {
        IrInstruction {
            kind,
            source: test_source(),
        }
    }

    fn empty_semantic() -> SemanticResult {
        Analyzer::new().analyze(&(Program { statements: vec![] }))
    }

    #[test]
    fn test_translate_constant_assignment() {
        let mut ir = IrProgram::default();

        ir.temporary_types.insert(TempId(0), SemanticType::Int);

        ir.instructions.push(ir_instruction(InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(42)),
        }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(program.instructions.len(), 2);

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::PushConstant(Literal::Integer(42))
        );

        assert_eq!(program.instructions[1].opcode, Opcode::StoreSlot(SlotId(0)));
    }

    #[test]
    fn test_translate_binary_addition() {
        let mut ir = IrProgram::default();

        ir.temporary_types.insert(TempId(0), SemanticType::Int);

        ir.instructions
            .push(ir_instruction(InstructionKind::Binary {
                destination: TempId(0),
                left: Operand::Constant(Literal::Integer(10)),
                operator: crate::parser::ast::BinaryOp::Add,
                right: Operand::Constant(Literal::Integer(5)),
            }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(program.instructions.len(), 4);

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::PushConstant(Literal::Integer(10))
        );

        assert_eq!(
            program.instructions[1].opcode,
            Opcode::PushConstant(Literal::Integer(5))
        );

        assert_eq!(
            program.instructions[2].opcode,
            Opcode::Binary {
                operator: crate::parser::ast::BinaryOp::Add,
                left_type: SemanticType::Int,
                right_type: SemanticType::Int,
            }
        );

        assert_eq!(program.instructions[3].opcode, Opcode::StoreSlot(SlotId(0)));
    }

    #[test]
    fn test_translate_mixed_type_string_concatenation() {
        let mut ir = IrProgram::default();
        ir.temporary_types.insert(TempId(0), SemanticType::String);
        ir.instructions
            .push(ir_instruction(InstructionKind::Binary {
                destination: TempId(0),
                left: Operand::Constant(Literal::String("value=".into())),
                operator: crate::parser::ast::BinaryOp::Add,
                right: Operand::Constant(Literal::Integer(42)),
            }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());
        assert!(result.errors.is_empty(), "{:#?}", result.errors);
        let program = result.program.unwrap();

        assert_eq!(
            program.instructions[2].opcode,
            Opcode::Binary {
                operator: crate::parser::ast::BinaryOp::Add,
                left_type: SemanticType::String,
                right_type: SemanticType::Int,
            }
        );
    }

    #[test]
    fn test_translate_print_constant() {
        let mut ir = IrProgram::default();

        ir.instructions.push(ir_instruction(InstructionKind::Print {
            value: Operand::Constant(Literal::Boolean(true)),
        }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(program.instructions.len(), 2);

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::PushConstant(Literal::Boolean(true))
        );

        assert_eq!(
            program.instructions[1].opcode,
            Opcode::Print {
                value_type: SemanticType::Bool,
            }
        );
    }

    #[test]
    fn test_resolve_forward_jump() {
        let mut ir = IrProgram::default();

        ir.instructions
            .push(ir_instruction(InstructionKind::Jump { target: LabelId(5) }));

        ir.instructions
            .push(ir_instruction(InstructionKind::Label(LabelId(5))));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(program.instructions.len(), 1);

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::Jump {
                target: InstructionIndex(1),
            }
        );
    }

    #[test]
    fn test_resolve_backward_jump() {
        let mut ir = IrProgram::default();

        ir.instructions
            .push(ir_instruction(InstructionKind::Label(LabelId(3))));

        ir.instructions
            .push(ir_instruction(InstructionKind::Jump { target: LabelId(3) }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::Jump {
                target: InstructionIndex(0),
            }
        );
    }

    #[test]
    fn test_missing_label_returns_error() {
        let mut ir = IrProgram::default();

        ir.instructions.push(ir_instruction(InstructionKind::Jump {
            target: LabelId(99),
        }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.program.is_none());
        assert_eq!(result.errors.len(), 1);

        assert!(result.errors[0].message.contains("Unresolved IR label"));
        assert_eq!(result.errors[0].ir_instruction_index, 0);
        assert_eq!(result.errors[0].node_id, NodeId(42));
    }

    #[test]
    fn test_missing_temporary_type_returns_error() {
        let mut ir = IrProgram::default();

        ir.instructions.push(ir_instruction(InstructionKind::Print {
            value: Operand::Temporary(TempId(8)),
        }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.program.is_none());
        assert_eq!(result.errors.len(), 1);

        assert!(
            result.errors[0]
                .message
                .contains("Could not determine the type")
        );
    }

    #[test]
    fn test_generated_instructions_preserve_source() {
        let mut ir = IrProgram::default();

        ir.temporary_types.insert(TempId(0), SemanticType::Int);

        let source = test_source();

        ir.instructions.push(IrInstruction {
            kind: InstructionKind::Move {
                destination: Place::Temporary(TempId(0)),
                source: Operand::Constant(Literal::Integer(7)),
            },
            source,
        });

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        for instruction in &program.instructions {
            assert_eq!(instruction.source.ir_instruction_index, 0);
            assert_eq!(instruction.source.node_id, source.node_id);
            assert_eq!(instruction.source.span, source.span);
        }
    }

    #[test]
    fn test_translate_conditional_jump() {
        let mut ir = IrProgram::default();

        ir.instructions
            .push(ir_instruction(InstructionKind::JumpIfFalse {
                condition: Operand::Constant(Literal::Boolean(false)),
                target: LabelId(7),
            }));

        ir.instructions
            .push(ir_instruction(InstructionKind::Label(LabelId(7))));

        ir.instructions.push(ir_instruction(InstructionKind::Print {
            value: Operand::Constant(Literal::Integer(42)),
        }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(program.instructions.len(), 4);

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::PushConstant(Literal::Boolean(false))
        );

        assert_eq!(
            program.instructions[1].opcode,
            Opcode::JumpIfFalse {
                target: InstructionIndex(2),
            }
        );

        assert_eq!(
            program.instructions[2].opcode,
            Opcode::PushConstant(Literal::Integer(42))
        );

        assert_eq!(
            program.instructions[3].opcode,
            Opcode::Print {
                value_type: SemanticType::Int,
            }
        );
    }

    #[test]
    fn test_conditional_jump_rejects_non_boolean_condition() {
        let mut ir = IrProgram::default();

        ir.instructions
            .push(ir_instruction(InstructionKind::JumpIfFalse {
                condition: Operand::Constant(Literal::Integer(10)),
                target: LabelId(7),
            }));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.program.is_none());
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("Boolean"));
    }

    #[test]
    fn test_jump_to_end_of_program() {
        let mut ir = IrProgram::default();

        ir.instructions.push(ir_instruction(InstructionKind::Jump {
            target: LabelId(10),
        }));

        ir.instructions
            .push(ir_instruction(InstructionKind::Label(LabelId(10))));

        let result = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(result.errors.is_empty());

        let program = result.program.unwrap();

        assert_eq!(program.instructions.len(), 1);

        assert_eq!(
            program.instructions[0].opcode,
            Opcode::Jump {
                target: InstructionIndex(1),
            }
        );
    }

    #[test]
    fn test_generated_constant_assignment_passes_validation() {
        let mut ir = IrProgram::default();

        ir.temporary_types.insert(TempId(0), SemanticType::Int);

        ir.instructions.push(ir_instruction(InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(42)),
        }));

        ir.instructions.push(ir_instruction(InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        }));

        let generation = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(generation.errors.is_empty());

        let program = generation.program.unwrap();

        let validation_errors = BytecodeValidator::validate(&program);

        assert!(
            validation_errors.is_empty(),
            "Generated bytecode failed validation: {validation_errors:#?}"
        );
    }

    #[test]
    fn test_generated_binary_operation_passes_validation() {
        let mut ir = IrProgram::default();

        ir.temporary_types.insert(TempId(0), SemanticType::Int);

        ir.instructions
            .push(ir_instruction(InstructionKind::Binary {
                destination: TempId(0),
                left: Operand::Constant(Literal::Integer(10)),
                operator: crate::parser::ast::BinaryOp::Add,
                right: Operand::Constant(Literal::Integer(5)),
            }));

        ir.instructions.push(ir_instruction(InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        }));

        let generation = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(generation.errors.is_empty());

        let program = generation.program.unwrap();

        let validation_errors = BytecodeValidator::validate(&program);

        assert!(
            validation_errors.is_empty(),
            "Generated bytecode failed validation: {validation_errors:#?}"
        );
    }

    #[test]
    fn test_generated_conditional_jump_passes_validation() {
        let mut ir = IrProgram::default();

        ir.instructions
            .push(ir_instruction(InstructionKind::JumpIfFalse {
                condition: Operand::Constant(Literal::Boolean(false)),
                target: LabelId(7),
            }));

        ir.instructions.push(ir_instruction(InstructionKind::Print {
            value: Operand::Constant(Literal::Integer(42)),
        }));

        ir.instructions
            .push(ir_instruction(InstructionKind::Label(LabelId(7))));

        let generation = BytecodeGenerator::new().generate(&ir, &empty_semantic());

        assert!(generation.errors.is_empty());

        let program = generation.program.unwrap();

        let validation_errors = BytecodeValidator::validate(&program);

        assert!(
            validation_errors.is_empty(),
            "Generated bytecode failed validation: {validation_errors:#?}"
        );
    }
}
