use crate::ir::instruction::{InstructionKind, IrInstruction, SourceInfo};
use crate::ir::operand::{Operand, Place, TempId};
use crate::ir::optimizer::constant_folding::fold_constants;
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
