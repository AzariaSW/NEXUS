use crate::lexer::token::Literal;
use crate::parser::ast::{BinaryOp, UnaryOp};

use super::super::instruction::InstructionKind;
use super::super::operand::{Operand, Place};
use super::super::program::IrProgram;

/// Folds unary and binary instructions whose operands are constants.
///
/// Returns the number of instructions successfully folded.
pub fn fold_constants(program: &mut IrProgram) -> usize {
    let mut folded_count = 0;

    for instruction in &mut program.instructions {
        let folded = match &instruction.kind {
            InstructionKind::Unary {
                destination,
                operator,
                operand: Operand::Constant(value),
            } => fold_unary(*operator, value).map(|result| (*destination, result)),

            InstructionKind::Binary {
                destination,
                left: Operand::Constant(left),
                operator,
                right: Operand::Constant(right),
            } => fold_binary(left, *operator, right).map(|result| (*destination, result)),

            _ => None,
        };

        if let Some((destination, value)) = folded {
            instruction.kind = InstructionKind::Move {
                destination: Place::Temporary(destination),
                source: Operand::Constant(value),
            };

            folded_count += 1;
        }
    }

    folded_count
}

// ------------------------------------------------------------
// UNARY CONSTANT FOLDING
// ------------------------------------------------------------

fn fold_unary(operator: UnaryOp, operand: &Literal) -> Option<Literal> {
    match (operator, operand) {
        (UnaryOp::Negate, Literal::Integer(value)) => value.checked_neg().map(Literal::Integer),

        (UnaryOp::Negate, Literal::Float(value)) => finite_float(-*value),

        (UnaryOp::Not, Literal::Boolean(value)) => Some(Literal::Boolean(!value)),

        _ => None,
    }
}

// ------------------------------------------------------------
// BINARY CONSTANT FOLDING
// ------------------------------------------------------------

fn fold_binary(left: &Literal, operator: BinaryOp, right: &Literal) -> Option<Literal> {
    use BinaryOp::*;

    match (operator, left, right) {
        // Integer arithmetic
        (Add, Literal::Integer(a), Literal::Integer(b)) => a.checked_add(*b).map(Literal::Integer),

        (Subtract, Literal::Integer(a), Literal::Integer(b)) => {
            a.checked_sub(*b).map(Literal::Integer)
        }

        (Multiply, Literal::Integer(a), Literal::Integer(b)) => {
            a.checked_mul(*b).map(Literal::Integer)
        }

        (Divide, Literal::Integer(a), Literal::Integer(b)) => {
            a.checked_div(*b).map(Literal::Integer)
        }

        (Modulo, Literal::Integer(a), Literal::Integer(b)) => {
            a.checked_rem(*b).map(Literal::Integer)
        }

        // Float arithmetic
        (Add, Literal::Float(a), Literal::Float(b)) => finite_float(*a + *b),

        (Subtract, Literal::Float(a), Literal::Float(b)) => finite_float(*a - *b),

        (Multiply, Literal::Float(a), Literal::Float(b)) => finite_float(*a * *b),

        (Divide, Literal::Float(a), Literal::Float(b)) => {
            if *b == 0.0 {
                None
            } else {
                finite_float(*a / *b)
            }
        }

        // String concatenation. When either operand is a string, convert both
        // literal values to their normal textual representation.
        (Add, Literal::String(_), _) | (Add, _, Literal::String(_)) => Some(Literal::String(
            format!("{}{}", literal_to_string(left), literal_to_string(right)),
        )),

        // Equality
        (Equal, Literal::Integer(a), Literal::Integer(b)) => Some(Literal::Boolean(a == b)),

        (Equal, Literal::Float(a), Literal::Float(b)) => Some(Literal::Boolean(a == b)),

        (Equal, Literal::Boolean(a), Literal::Boolean(b)) => Some(Literal::Boolean(a == b)),

        (Equal, Literal::String(a), Literal::String(b)) => Some(Literal::Boolean(a == b)),

        // Inequality
        (NotEqual, Literal::Integer(a), Literal::Integer(b)) => Some(Literal::Boolean(a != b)),

        (NotEqual, Literal::Float(a), Literal::Float(b)) => Some(Literal::Boolean(a != b)),

        (NotEqual, Literal::Boolean(a), Literal::Boolean(b)) => Some(Literal::Boolean(a != b)),

        (NotEqual, Literal::String(a), Literal::String(b)) => Some(Literal::Boolean(a != b)),

        // Integer comparisons
        (Less, Literal::Integer(a), Literal::Integer(b)) => Some(Literal::Boolean(a < b)),

        (Greater, Literal::Integer(a), Literal::Integer(b)) => Some(Literal::Boolean(a > b)),

        (LessEqual, Literal::Integer(a), Literal::Integer(b)) => Some(Literal::Boolean(a <= b)),

        (GreaterEqual, Literal::Integer(a), Literal::Integer(b)) => Some(Literal::Boolean(a >= b)),

        // Float comparisons
        (Less, Literal::Float(a), Literal::Float(b)) => Some(Literal::Boolean(a < b)),

        (Greater, Literal::Float(a), Literal::Float(b)) => Some(Literal::Boolean(a > b)),

        (LessEqual, Literal::Float(a), Literal::Float(b)) => Some(Literal::Boolean(a <= b)),

        (GreaterEqual, Literal::Float(a), Literal::Float(b)) => Some(Literal::Boolean(a >= b)),

        // Logical operations
        (And, Literal::Boolean(a), Literal::Boolean(b)) => Some(Literal::Boolean(*a && *b)),

        (Or, Literal::Boolean(a), Literal::Boolean(b)) => Some(Literal::Boolean(*a || *b)),

        // Unsupported or incompatible combinations
        _ => None,
    }
}

fn literal_to_string(value: &Literal) -> String {
    match value {
        Literal::Integer(value) => value.to_string(),
        Literal::Float(value) => value.to_string(),
        Literal::Boolean(value) => value.to_string(),
        Literal::String(value) => value.clone(),
    }
}

// ------------------------------------------------------------
// FLOAT SAFETY
// ------------------------------------------------------------

/// Rejects infinity and NaN results.
fn finite_float(value: f64) -> Option<Literal> {
    if value.is_finite() {
        Some(Literal::Float(value))
    } else {
        None
    }
}
