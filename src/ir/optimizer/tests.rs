use crate::ir::instruction::{InstructionKind, IrInstruction, SourceInfo};
use crate::ir::operand::{Operand, Place, TempId};
use crate::ir::optimizer::constant_folding::fold_constants;
use crate::ir::optimizer::constant_propagation::propagate_constants;
use crate::ir::program::IrProgram;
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

fn binary_instruction(
    destination: TempId,
    left: Literal,
    operator: BinaryOp,
    right: Literal,
) -> IrInstruction {
    IrInstruction {
        kind: InstructionKind::Binary {
            destination,
            left: Operand::Constant(left),
            operator,
            right: Operand::Constant(right),
        },
        source: test_source(),
    }
}

fn unary_instruction(destination: TempId, operator: UnaryOp, operand: Literal) -> IrInstruction {
    IrInstruction {
        kind: InstructionKind::Unary {
            destination,
            operator,
            operand: Operand::Constant(operand),
        },
        source: test_source(),
    }
}

fn assert_folded(program: &IrProgram, index: usize, destination: TempId, expected: Literal) {
    assert_eq!(
        program.instructions[index].kind,
        InstructionKind::Move {
            destination: Place::Temporary(destination),
            source: Operand::Constant(expected),
        }
    );
}

// ------------------------------------------------------------
// ARITHMETIC
// ------------------------------------------------------------

#[test]
fn folds_integer_arithmetic() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Integer(10),
        BinaryOp::Add,
        Literal::Integer(5),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Integer(15));
}

#[test]
fn folds_float_arithmetic() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Float(2.5),
        BinaryOp::Multiply,
        Literal::Float(4.0),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Float(10.0));
}

#[test]
fn folds_integer_division() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Integer(20),
        BinaryOp::Divide,
        Literal::Integer(4),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Integer(5));
}

#[test]
fn folds_integer_modulo() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Integer(17),
        BinaryOp::Modulo,
        Literal::Integer(5),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Integer(2));
}

#[test]
fn folds_mixed_type_string_concatenation() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::String("value=".into()),
        BinaryOp::Add,
        Literal::Integer(42),
    ));
    program.instructions.push(binary_instruction(
        TempId(1),
        Literal::Boolean(true),
        BinaryOp::Add,
        Literal::String("!".into()),
    ));

    assert_eq!(fold_constants(&mut program), 2);
    assert_folded(&program, 0, TempId(0), Literal::String("value=42".into()));
    assert_folded(&program, 1, TempId(1), Literal::String("true!".into()));
}

// ------------------------------------------------------------
// UNARY OPERATIONS
// ------------------------------------------------------------

#[test]
fn folds_integer_negation() {
    let mut program = IrProgram::default();

    program.instructions.push(unary_instruction(
        TempId(0),
        UnaryOp::Negate,
        Literal::Integer(12),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Integer(-12));
}

#[test]
fn folds_boolean_not() {
    let mut program = IrProgram::default();

    program.instructions.push(unary_instruction(
        TempId(0),
        UnaryOp::Not,
        Literal::Boolean(true),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Boolean(false));
}

// ------------------------------------------------------------
// STRINGS AND COMPARISONS
// ------------------------------------------------------------

#[test]
fn folds_string_concatenation() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::String("NEX".into()),
        BinaryOp::Add,
        Literal::String("US".into()),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::String("NEXUS".into()));
}

#[test]
fn folds_numeric_comparison() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Integer(10),
        BinaryOp::Greater,
        Literal::Integer(5),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Boolean(true));
}

#[test]
fn folds_boolean_equality() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Boolean(true),
        BinaryOp::Equal,
        Literal::Boolean(false),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Boolean(false));
}

#[test]
fn folds_logical_operations() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Boolean(true),
        BinaryOp::And,
        Literal::Boolean(false),
    ));

    assert_eq!(fold_constants(&mut program), 1);

    assert_folded(&program, 0, TempId(0), Literal::Boolean(false));
}

// ------------------------------------------------------------
// UNSAFE OR UNSUPPORTED OPERATIONS
// ------------------------------------------------------------

#[test]
fn does_not_fold_integer_division_by_zero() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Integer(10),
        BinaryOp::Divide,
        Literal::Integer(0),
    ));

    let original = program.instructions[0].kind.clone();

    assert_eq!(fold_constants(&mut program), 0);
    assert_eq!(program.instructions[0].kind, original);
}

#[test]
fn does_not_fold_integer_overflow() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Integer(i64::MAX),
        BinaryOp::Add,
        Literal::Integer(1),
    ));

    let original = program.instructions[0].kind.clone();

    assert_eq!(fold_constants(&mut program), 0);
    assert_eq!(program.instructions[0].kind, original);
}

#[test]
fn does_not_fold_float_division_by_zero() {
    let mut program = IrProgram::default();

    program.instructions.push(binary_instruction(
        TempId(0),
        Literal::Float(10.0),
        BinaryOp::Divide,
        Literal::Float(0.0),
    ));

    assert_eq!(fold_constants(&mut program), 0);
    assert!(matches!(
        program.instructions[0].kind,
        InstructionKind::Binary { .. }
    ));
}

#[test]
fn does_not_fold_non_constant_operands() {
    let mut program = IrProgram::default();

    program.instructions.push(IrInstruction {
        kind: InstructionKind::Binary {
            destination: TempId(1),
            left: Operand::Temporary(TempId(0)),
            operator: BinaryOp::Add,
            right: Operand::Constant(Literal::Integer(5)),
        },
        source: test_source(),
    });

    assert_eq!(fold_constants(&mut program), 0);

    assert!(matches!(
        program.instructions[0].kind,
        InstructionKind::Binary { .. }
    ));
}

// ------------------------------------------------------------
// METADATA PRESERVATION
// ------------------------------------------------------------

#[test]
fn preserves_source_information_and_temporary_type() {
    use crate::semantic::types::SemanticType;

    let source = test_source();
    let mut program = IrProgram::default();

    program.temporary_types.insert(TempId(0), SemanticType::Int);

    program.instructions.push(IrInstruction {
        kind: InstructionKind::Binary {
            destination: TempId(0),
            left: Operand::Constant(Literal::Integer(2)),
            operator: BinaryOp::Add,
            right: Operand::Constant(Literal::Integer(3)),
        },
        source,
    });

    assert_eq!(fold_constants(&mut program), 1);

    assert_eq!(program.instructions[0].source, source);
    assert_eq!(
        program.temporary_types.get(&TempId(0)),
        Some(&SemanticType::Int)
    );
}

// ------------------------------------------------------------
// CONSTANT PROPAGATION
// ------------------------------------------------------------

#[test]
fn propagates_direct_temporary_value() {
    let mut program = IrProgram::default();

    // t0 = 10
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(10)),
        },
        source: test_source(),
    });

    // t1 = t0
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(1)),
            source: Operand::Temporary(TempId(0)),
        },
        source: test_source(),
    });

    assert_eq!(propagate_constants(&mut program), 1);

    assert_eq!(
        program.instructions[1].kind,
        InstructionKind::Move {
            destination: Place::Temporary(TempId(1)),
            source: Operand::Constant(Literal::Integer(10)),
        }
    );
}

#[test]
fn propagates_temporary_value_into_binary_instruction() {
    let mut program = IrProgram::default();

    // t0 = 10
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(10)),
        },
        source: test_source(),
    });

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

    assert_eq!(propagate_constants(&mut program), 1);

    assert_eq!(
        program.instructions[1].kind,
        InstructionKind::Binary {
            destination: TempId(1),
            left: Operand::Constant(Literal::Integer(10)),
            operator: BinaryOp::Add,
            right: Operand::Constant(Literal::Integer(5)),
        }
    );
}

#[test]
fn propagates_multiple_uses_of_same_temporary() {
    let mut program = IrProgram::default();

    // t0 = 7
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(7)),
        },
        source: test_source(),
    });

    // print t0
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        },
        source: test_source(),
    });

    // print t0 again
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        },
        source: test_source(),
    });

    assert_eq!(propagate_constants(&mut program), 2);

    for index in 1..=2 {
        assert_eq!(
            program.instructions[index].kind,
            InstructionKind::Print {
                value: Operand::Constant(Literal::Integer(7)),
            }
        );
    }
}

#[test]
fn does_not_propagate_unknown_temporary() {
    let mut program = IrProgram::default();

    // t1 = t0 + 5, but t0 has no known value.
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Binary {
            destination: TempId(1),
            left: Operand::Temporary(TempId(0)),
            operator: BinaryOp::Add,
            right: Operand::Constant(Literal::Integer(5)),
        },
        source: test_source(),
    });

    assert_eq!(propagate_constants(&mut program), 0);

    assert!(matches!(
        program.instructions[0].kind,
        InstructionKind::Binary {
            left: Operand::Temporary(TempId(0)),
            ..
        }
    ));
}

#[test]
fn does_not_propagate_across_label() {
    let mut program = IrProgram::default();

    // t0 = 10
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(10)),
        },
        source: test_source(),
    });

    // label L0
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Label(crate::ir::operand::LabelId(0)),
        source: test_source(),
    });

    // print t0
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        },
        source: test_source(),
    });

    assert_eq!(propagate_constants(&mut program), 0);

    assert!(matches!(
        program.instructions[2].kind,
        InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        }
    ));
}

#[test]
fn does_not_propagate_across_jump() {
    let mut program = IrProgram::default();

    // t0 = 10
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(10)),
        },
        source: test_source(),
    });

    // jump L0
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Jump {
            target: crate::ir::operand::LabelId(0),
        },
        source: test_source(),
    });

    // print t0
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        },
        source: test_source(),
    });

    assert_eq!(propagate_constants(&mut program), 0);

    assert!(matches!(
        program.instructions[2].kind,
        InstructionKind::Print {
            value: Operand::Temporary(TempId(0)),
        }
    ));
}

#[test]
fn preserves_source_information_and_temporary_types_during_propagation() {
    use crate::semantic::types::SemanticType;

    let source = test_source();
    let mut program = IrProgram::default();

    program.temporary_types.insert(TempId(0), SemanticType::Int);
    program.temporary_types.insert(TempId(1), SemanticType::Int);

    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(42)),
        },
        source,
    });

    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(1)),
            source: Operand::Temporary(TempId(0)),
        },
        source,
    });

    assert_eq!(propagate_constants(&mut program), 1);

    assert_eq!(program.instructions[1].source, source);
    assert_eq!(
        program.temporary_types.get(&TempId(0)),
        Some(&SemanticType::Int)
    );
    assert_eq!(
        program.temporary_types.get(&TempId(1)),
        Some(&SemanticType::Int)
    );
}

#[test]
fn optimization_pipeline_propagates_then_folds_constants() {
    use crate::ir::optimizer::optimize;

    let mut program = IrProgram::default();

    // t0 = 10
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Move {
            destination: Place::Temporary(TempId(0)),
            source: Operand::Constant(Literal::Integer(10)),
        },
        source: test_source(),
    });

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

    // t2 = t1 * 2
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Binary {
            destination: TempId(2),
            left: Operand::Temporary(TempId(1)),
            operator: BinaryOp::Multiply,
            right: Operand::Constant(Literal::Integer(2)),
        },
        source: test_source(),
    });

    // print t2
    program.instructions.push(IrInstruction {
        kind: InstructionKind::Print {
            value: Operand::Temporary(TempId(2)),
        },
        source: test_source(),
    });

    let stats = optimize(&mut program);

    assert!(stats.constant_propagation > 0);
    assert!(stats.constant_folding > 0);

    assert_eq!(program.instructions.len(), 1);

    assert_eq!(
        program.instructions[0].kind,
        InstructionKind::Print {
            value: Operand::Constant(Literal::Integer(30)),
        }
    );
}
