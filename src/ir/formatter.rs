use std::fmt::Write;

use crate::lexer::token::Literal;
use crate::parser::ast::{BinaryOp, UnaryOp};

use super::instruction::{InstructionKind, IrInstruction};
use super::operand::{LabelId, Operand, Place, TempId};
use super::program::IrProgram;

/// Converts an IR program into human-readable TAC.
pub fn format_program(program: &IrProgram) -> String {
    let mut output = String::new();

    for instruction in &program.instructions {
        let line = format_instruction(instruction);
        writeln!(&mut output, "{line}").expect("Writing to a String cannot fail");
    }

    output
}

fn format_instruction(instruction: &IrInstruction) -> String {
    match &instruction.kind {
        InstructionKind::Move {
            destination,
            source,
        } => {
            format!(
                "{} = {}",
                format_place(*destination),
                format_operand(source),
            )
        }

        InstructionKind::Unary {
            destination,
            operator,
            operand,
        } => {
            format!(
                "{} = {}{}",
                format_temp(*destination),
                format_unary_operator(*operator),
                format_operand(operand),
            )
        }

        InstructionKind::Binary {
            destination,
            left,
            operator,
            right,
        } => {
            format!(
                "{} = {} {} {}",
                format_temp(*destination),
                format_operand(left),
                format_binary_operator(*operator),
                format_operand(right),
            )
        }

        InstructionKind::Print { value } => {
            format!("print {}", format_operand(value))
        }

        InstructionKind::Label(label) => {
            format!("{}:", format_label(*label))
        }

        InstructionKind::Jump { target } => {
            format!("goto {}", format_label(*target))
        }

        InstructionKind::JumpIfFalse { condition, target } => {
            format!(
                "if_false {} goto {}",
                format_operand(condition),
                format_label(*target),
            )
        }
    }
}

fn format_operand(operand: &Operand) -> String {
    match operand {
        Operand::Constant(literal) => format_literal(literal),
        Operand::Variable(symbol_id) => format!("v{}", symbol_id.0),
        Operand::Temporary(temp_id) => format_temp(*temp_id),
    }
}

fn format_place(place: Place) -> String {
    match place {
        Place::Variable(symbol_id) => format!("v{}", symbol_id.0),
        Place::Temporary(temp_id) => format_temp(temp_id),
    }
}

fn format_temp(temp_id: TempId) -> String {
    format!("t{}", temp_id.0)
}

fn format_label(label_id: LabelId) -> String {
    format!("L{}", label_id.0)
}

fn format_literal(literal: &Literal) -> String {
    match literal {
        Literal::Integer(value) => value.to_string(),
        Literal::Float(value) => format!("{value:?}"),
        Literal::Boolean(value) => value.to_string(),
        Literal::String(value) => format!("{value:?}"),
    }
}

fn format_unary_operator(operator: UnaryOp) -> &'static str {
    match operator {
        UnaryOp::Negate => "-",
        UnaryOp::Not => "!",
    }
}

fn format_binary_operator(operator: BinaryOp) -> &'static str {
    match operator {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Modulo => "%",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::Greater => ">",
        BinaryOp::LessEqual => "<=",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashMap;

    use crate::parser::ast::{NodeId, Position, Span};
    use crate::semantic::types::SemanticType;

    use super::super::instruction::SourceInfo;

    fn source_info() -> SourceInfo {
        SourceInfo {
            node_id: NodeId(0),
            span: Span {
                start: Position { line: 1, column: 1 },
                end: Position { line: 1, column: 5 },
            },
        }
    }

    fn instruction(kind: InstructionKind) -> IrInstruction {
        IrInstruction {
            kind,
            source: source_info(),
        }
    }

    #[test]
    fn test_format_move_instruction() {
        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Move {
                destination: Place::Variable(crate::semantic::symbol_table::SymbolId(3)),
                source: Operand::Constant(Literal::Integer(42)),
            })],
            temporary_types: HashMap::new(),
        };

        assert_eq!(format_program(&program), "v3 = 42\n");
    }

    #[test]
    fn test_format_binary_instruction() {
        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Binary {
                destination: TempId(0),
                left: Operand::Constant(Literal::Integer(5)),
                operator: BinaryOp::Multiply,
                right: Operand::Constant(Literal::Integer(4)),
            })],
            temporary_types: HashMap::new(),
        };

        assert_eq!(format_program(&program), "t0 = 5 * 4\n");
    }

    #[test]
    fn test_format_control_flow_instructions() {
        let program = IrProgram {
            instructions: vec![
                instruction(InstructionKind::Label(LabelId(0))),
                instruction(InstructionKind::JumpIfFalse {
                    condition: Operand::Temporary(TempId(1)),
                    target: LabelId(2),
                }),
                instruction(InstructionKind::Jump { target: LabelId(0) }),
                instruction(InstructionKind::Label(LabelId(2))),
            ],
            temporary_types: HashMap::new(),
        };

        assert_eq!(
            format_program(&program),
            "L0:\nif_false t1 goto L2\ngoto L0\nL2:\n"
        );
    }

    #[test]
    fn test_format_string_literal() {
        let program = IrProgram {
            instructions: vec![instruction(InstructionKind::Print {
                value: Operand::Constant(Literal::String("Hello\nNEXUS".to_string())),
            })],
            temporary_types: HashMap::new(),
        };

        assert_eq!(format_program(&program), "print \"Hello\\nNEXUS\"\n");
    }
}
