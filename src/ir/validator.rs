use std::collections::{HashMap, HashSet};

use crate::semantic::analyzer::SemanticResult;
use crate::semantic::symbol_table::SymbolId;

use super::instruction::{InstructionKind, SourceInfo};
use super::operand::{LabelId, Operand, Place, TempId};
use super::program::IrProgram;

/// Represents a structural error found during IR validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrValidationError {
    /// Description of the validation failure.
    pub message: String,

    /// Index of the instruction where the problem was detected.
    pub instruction_index: usize,

    /// Original source location associated with that instruction.
    pub source: SourceInfo,
}

impl IrValidationError {
    pub fn new(message: impl Into<String>, instruction_index: usize, source: SourceInfo) -> Self {
        Self {
            message: message.into(),
            instruction_index,
            source,
        }
    }
}

impl std::fmt::Display for IrValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "IR validation error at instruction {} (line {}, column {}): {}",
            self.instruction_index,
            self.source.span.start.line,
            self.source.span.start.column,
            self.message
        )
    }
}

impl std::error::Error for IrValidationError {}

/// Performs structural validation of an IR program.
pub struct IrValidator;

impl IrValidator {
    /// Checks for duplicate labels and jumps to undefined labels.
    pub fn validate_labels(program: &IrProgram) -> Vec<IrValidationError> {
        let mut errors = Vec::new();

        // ----------------------------------------------------
        // PASS 1: COLLECT LABEL DEFINITIONS
        // ----------------------------------------------------

        let mut defined_labels = HashSet::<LabelId>::new();

        for (index, instruction) in program.instructions.iter().enumerate() {
            if let InstructionKind::Label(label_id) = &instruction.kind {
                if !defined_labels.insert(*label_id) {
                    errors.push(IrValidationError::new(
                        format!("Label {:?} is defined more than once.", label_id),
                        index,
                        instruction.source,
                    ));
                }
            }
        }

        // ----------------------------------------------------
        // PASS 2: CHECK JUMP TARGETS
        // ----------------------------------------------------

        for (index, instruction) in program.instructions.iter().enumerate() {
            let target = match &instruction.kind {
                InstructionKind::Jump { target } => Some(target),

                InstructionKind::JumpIfFalse { target, .. } => Some(target),

                _ => None,
            };

            if let Some(target) = target {
                if !defined_labels.contains(target) {
                    errors.push(IrValidationError::new(
                        format!("Jump target {:?} is not defined.", target),
                        index,
                        instruction.source,
                    ));
                }
            }
        }

        errors
    }

    /// Checks temporary definitions, uses, and type information.
    pub fn validate_temporaries(program: &IrProgram) -> Vec<IrValidationError> {
        let mut errors = Vec::new();

        // Stores the first definition of each temporary.
        let mut definitions: HashMap<TempId, (usize, SourceInfo)> = HashMap::new();

        // --------------------------------------------------------
        // CHECK TEMPORARY USES AND DEFINITIONS
        // --------------------------------------------------------

        for (index, instruction) in program.instructions.iter().enumerate() {
            let mut uses = Vec::new();
            let mut definition = None;

            match &instruction.kind {
                InstructionKind::Move {
                    destination,
                    source,
                } => {
                    if let Operand::Temporary(temp_id) = source {
                        uses.push(*temp_id);
                    }

                    if let Place::Temporary(temp_id) = destination {
                        definition = Some(*temp_id);
                    }
                }

                InstructionKind::Unary {
                    destination,
                    operand,
                    ..
                } => {
                    if let Operand::Temporary(temp_id) = operand {
                        uses.push(*temp_id);
                    }

                    definition = Some(*destination);
                }

                InstructionKind::Binary {
                    destination,
                    left,
                    right,
                    ..
                } => {
                    if let Operand::Temporary(temp_id) = left {
                        uses.push(*temp_id);
                    }

                    if let Operand::Temporary(temp_id) = right {
                        uses.push(*temp_id);
                    }

                    definition = Some(*destination);
                }

                InstructionKind::Print { value } => {
                    if let Operand::Temporary(temp_id) = value {
                        uses.push(*temp_id);
                    }
                }

                InstructionKind::JumpIfFalse { condition, .. } => {
                    if let Operand::Temporary(temp_id) = condition {
                        uses.push(*temp_id);
                    }
                }

                InstructionKind::Label(_) | InstructionKind::Jump { .. } => {}
            }

            // ----------------------------------------------------
            // CHECK USES BEFORE DEFINITIONS
            // ----------------------------------------------------

            let mut checked_uses = HashSet::new();

            for temp_id in uses {
                // Avoid reporting the same missing temporary twice
                // within one instruction.
                if !checked_uses.insert(temp_id) {
                    continue;
                }

                if !definitions.contains_key(&temp_id) {
                    errors.push(IrValidationError::new(
                        format!("Temporary {:?} is used before it is defined.", temp_id),
                        index,
                        instruction.source,
                    ));
                }
            }

            // ----------------------------------------------------
            // RECORD TEMPORARY DEFINITION
            // ----------------------------------------------------

            if let Some(temp_id) = definition {
                if definitions.contains_key(&temp_id) {
                    errors.push(IrValidationError::new(
                        format!("Temporary {:?} is defined more than once.", temp_id),
                        index,
                        instruction.source,
                    ));
                } else {
                    definitions.insert(temp_id, (index, instruction.source));
                }
            }
        }

        // --------------------------------------------------------
        // CHECK TEMPORARY TYPE INFORMATION
        // --------------------------------------------------------

        for (temp_id, (index, source)) in &definitions {
            if !program.temporary_types.contains_key(temp_id) {
                errors.push(IrValidationError::new(
                    format!("Temporary {:?} has no registered type.", temp_id),
                    *index,
                    *source,
                ));
            }
        }

        errors
    }

    /// Checks that every variable reference points to a known symbol.
    pub fn validate_variables(
        program: &IrProgram,
        valid_symbols: &HashSet<SymbolId>,
    ) -> Vec<IrValidationError> {
        let mut errors = Vec::new();

        for (index, instruction) in program.instructions.iter().enumerate() {
            let mut referenced_symbols = Vec::new();

            match &instruction.kind {
                InstructionKind::Move {
                    destination,
                    source,
                } => {
                    if let Place::Variable(id) = destination {
                        referenced_symbols.push(*id);
                    }

                    if let Operand::Variable(id) = source {
                        referenced_symbols.push(*id);
                    }
                }

                InstructionKind::Unary { operand, .. } => {
                    if let Operand::Variable(id) = operand {
                        referenced_symbols.push(*id);
                    }
                }

                InstructionKind::Binary { left, right, .. } => {
                    if let Operand::Variable(id) = left {
                        referenced_symbols.push(*id);
                    }

                    if let Operand::Variable(id) = right {
                        referenced_symbols.push(*id);
                    }
                }

                InstructionKind::Print { value } => {
                    if let Operand::Variable(id) = value {
                        referenced_symbols.push(*id);
                    }
                }

                InstructionKind::JumpIfFalse { condition, .. } => {
                    if let Operand::Variable(id) = condition {
                        referenced_symbols.push(*id);
                    }
                }

                InstructionKind::Label(_) | InstructionKind::Jump { .. } => {}
            }

            for symbol_id in referenced_symbols {
                if !valid_symbols.contains(&symbol_id) {
                    errors.push(IrValidationError::new(
                        format!(
                            "Variable reference {:?} does not exist in the semantic symbol table.",
                            symbol_id
                        ),
                        index,
                        instruction.source,
                    ));
                }
            }
        }

        errors
    }

    pub fn validate(program: &IrProgram, semantic: &SemanticResult) -> Vec<IrValidationError> {
        let valid_symbols: HashSet<SymbolId> =
            semantic.symbols.iter().map(|symbol| symbol.id).collect();

        let mut errors = Vec::new();

        errors.extend(Self::validate_labels(program));
        errors.extend(Self::validate_temporaries(program));
        errors.extend(Self::validate_variables(program, &valid_symbols));

        errors
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::parser::ast::{NodeId, Position, Span};
    use crate::semantic::symbol_table::SymbolId;

    use super::super::instruction::{InstructionKind, IrInstruction, SourceInfo};
    use super::super::operand::{LabelId, Operand, Place, TempId};
    use super::super::program::IrProgram;

    fn source_info() -> SourceInfo {
        SourceInfo {
            node_id: NodeId(0),
            span: Span::new(
                Position { line: 1, column: 1 },
                Position { line: 1, column: 5 },
            ),
        }
    }

    fn instruction(kind: InstructionKind) -> IrInstruction {
        IrInstruction {
            kind,
            source: source_info(),
        }
    }

    #[test]
    fn test_valid_forward_jump() {
        let program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Jump { target: LabelId(0) }),
                instruction(InstructionKind::Label(LabelId(0))),
            ],
            ..Default::default()
        };

        let errors = IrValidator::validate_labels(&program);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_valid_backward_jump() {
        let program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Label(LabelId(0))),
                instruction(InstructionKind::Jump { target: LabelId(0) }),
            ],
            ..Default::default()
        };

        let errors = IrValidator::validate_labels(&program);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_duplicate_label() {
        let program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Label(LabelId(0))),
                instruction(InstructionKind::Label(LabelId(0))),
            ],
            ..Default::default()
        };

        let errors = IrValidator::validate_labels(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("defined more than once"));
        assert_eq!(errors[0].instruction_index, 1);
    }

    #[test]
    fn test_undefined_jump_target() {
        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Jump { target: LabelId(5) })],
            ..Default::default()
        };

        let errors = IrValidator::validate_labels(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("not defined"));
        assert_eq!(errors[0].instruction_index, 0);
    }

    #[test]
    fn test_undefined_conditional_jump_target() {
        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::JumpIfFalse {
                condition: Operand::Constant(crate::lexer::token::Literal::Boolean(false)),
                target: LabelId(3),
            })],
            ..Default::default()
        };

        let errors = IrValidator::validate_labels(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("not defined"));
    }

    #[test]
    fn test_valid_temporary_usage() {
        use crate::semantic::types::SemanticType;

        let temp0 = TempId(0);
        let temp1 = TempId(1);

        let mut program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Binary {
                    destination: temp0,
                    left: Operand::Constant(crate::lexer::token::Literal::Integer(5)),
                    operator: crate::parser::ast::BinaryOp::Add,
                    right: Operand::Constant(crate::lexer::token::Literal::Integer(3)),
                }),
                instruction(InstructionKind::Binary {
                    destination: temp1,
                    left: Operand::Temporary(temp0),
                    operator: crate::parser::ast::BinaryOp::Multiply,
                    right: Operand::Constant(crate::lexer::token::Literal::Integer(2)),
                }),
                instruction(InstructionKind::Print {
                    value: Operand::Temporary(temp1),
                }),
            ],
            ..Default::default()
        };

        program.temporary_types.insert(temp0, SemanticType::Int);
        program.temporary_types.insert(temp1, SemanticType::Int);

        let errors = IrValidator::validate_temporaries(&program);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_temporary_used_before_definition() {
        use crate::semantic::types::SemanticType;

        let temp0 = TempId(0);
        let temp1 = TempId(1);

        let mut program = IrProgram {
            instructions: vec![instruction(InstructionKind::Binary {
                destination: temp0,
                left: Operand::Temporary(temp1),
                operator: crate::parser::ast::BinaryOp::Add,
                right: Operand::Constant(crate::lexer::token::Literal::Integer(3)),
            })],
            ..Default::default()
        };

        // t0 is defined, so it needs a registered type.
        // t1 is intentionally undefined.
        program.temporary_types.insert(temp0, SemanticType::Int);

        let errors = IrValidator::validate_temporaries(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("used before it is defined"));
    }

    #[test]
    fn test_duplicate_temporary_definition() {
        use crate::semantic::types::SemanticType;

        let temp0 = TempId(0);

        let mut program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Move {
                    destination: Place::Temporary(temp0),
                    source: Operand::Constant(crate::lexer::token::Literal::Integer(5)),
                }),
                instruction(InstructionKind::Move {
                    destination: Place::Temporary(temp0),
                    source: Operand::Constant(crate::lexer::token::Literal::Integer(10)),
                }),
            ],
            ..Default::default()
        };

        program.temporary_types.insert(temp0, SemanticType::Int);

        let errors = IrValidator::validate_temporaries(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("defined more than once"));
    }

    #[test]
    fn test_temporary_without_registered_type() {
        let temp0 = TempId(0);

        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Move {
                destination: Place::Temporary(temp0),
                source: Operand::Constant(crate::lexer::token::Literal::Integer(5)),
            })],
            ..Default::default()
        };

        let errors = IrValidator::validate_temporaries(&program);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("no registered type"));
    }

    #[test]
    fn test_temporary_used_in_conditional_jump() {
        use crate::semantic::types::SemanticType;

        let temp0 = TempId(0);

        let mut program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Move {
                    destination: Place::Temporary(temp0),
                    source: Operand::Constant(crate::lexer::token::Literal::Boolean(true)),
                }),
                instruction(InstructionKind::JumpIfFalse {
                    condition: Operand::Temporary(temp0),
                    target: LabelId(0),
                }),
                instruction(InstructionKind::Label(LabelId(0))),
            ],
            ..Default::default()
        };

        program.temporary_types.insert(temp0, SemanticType::Bool);

        let errors = IrValidator::validate_temporaries(&program);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_valid_variable_references() {
        let symbol0 = SymbolId(0);
        let symbol1 = SymbolId(1);

        let program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Move {
                    destination: Place::Variable(symbol1),
                    source: Operand::Variable(symbol0),
                }),
                instruction(InstructionKind::Print {
                    value: Operand::Variable(symbol1),
                }),
            ],
            ..Default::default()
        };

        let valid_symbols = HashSet::from([symbol0, symbol1]);

        let errors = IrValidator::validate_variables(&program, &valid_symbols);

        assert!(errors.is_empty());
    }

    #[test]
    fn test_undefined_variable_reference() {
        let symbol0 = SymbolId(0);
        let symbol1 = SymbolId(1);

        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Move {
                destination: Place::Variable(symbol0),
                source: Operand::Variable(symbol1),
            })],
            ..Default::default()
        };

        let valid_symbols = HashSet::from([symbol0]);

        let errors = IrValidator::validate_variables(&program, &valid_symbols);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("does not exist"));
        assert_eq!(errors[0].instruction_index, 0);
    }

    #[test]
    fn test_undefined_variable_destination() {
        let symbol0 = SymbolId(0);

        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Move {
                destination: Place::Variable(symbol0),
                source: Operand::Constant(crate::lexer::token::Literal::Integer(10)),
            })],
            ..Default::default()
        };

        let valid_symbols = HashSet::new();

        let errors = IrValidator::validate_variables(&program, &valid_symbols);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("does not exist"));
    }
}
