use crate::bytecode::instruction::{ BytecodeSource, InstructionIndex, Opcode };
use crate::bytecode::program::{ BytecodeProgram, SlotId };
use crate::parser::ast::{ BinaryOp, UnaryOp };

use super::error::RuntimeError;
use super::value::RuntimeValue;

/// Executes a NEXUS bytecode program.
pub struct VirtualMachine<'a> {
    program: &'a BytecodeProgram,
    instruction_pointer: usize,
    slots: Vec<Option<RuntimeValue>>,
    stack: Vec<RuntimeValue>,
    output: Vec<String>,
}

impl<'a> VirtualMachine<'a> {
    /// Creates a VM with fresh runtime state.
    pub fn new(program: &'a BytecodeProgram) -> Self {
        Self {
            program,
            instruction_pointer: 0,
            slots: vec![None; program.slots.len()],
            stack: Vec::new(),
            output: Vec::new(),
        }
    }

    /// Returns the output produced by Print instructions.
    pub fn output(&self) -> &[String] {
        &self.output
    }

    pub fn instruction_pointer(&self) -> usize {
        self.instruction_pointer
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub fn stack_depth(&self) -> usize {
        self.stack.len()
    }

    /// Executes the supported bytecode instructions.
    pub fn run(&mut self) -> Result<(), RuntimeError> {
        while self.instruction_pointer < self.program.instructions.len() {
            let index = self.instruction_pointer;
            let instruction = self.program.instructions[index].clone();

            let jumped = self.execute_instruction(instruction.opcode, instruction.source, index)?;

            if !jumped {
                self.instruction_pointer += 1;
            }
        }

        Ok(())
    }

    fn execute_instruction(
        &mut self,
        opcode: Opcode,
        source: BytecodeSource,
        index: usize
    ) -> Result<bool, RuntimeError> {
        match opcode {
            Opcode::PushConstant(literal) => {
                self.stack.push(RuntimeValue::from_literal(&literal));
            }

            Opcode::StoreSlot(slot_id) => {
                let value = self.stack
                    .last()
                    .cloned()
                    .ok_or_else(|| {
                        RuntimeError::new("Operand stack underflow during StoreSlot", index, source)
                    })?;

                let slot = self.program
                    .get_slot(slot_id)
                    .ok_or_else(|| {
                        RuntimeError::new(format!("Invalid slot ID: {}", slot_id.0), index, source)
                    })?;

                if value.semantic_type() != slot.ty {
                    return Err(
                        RuntimeError::new(
                            format!(
                                "Type mismatch when storing into slot {}: expected {:?}, found {:?}",
                                slot_id.0,
                                slot.ty,
                                value.semantic_type()
                            ),
                            index,
                            source
                        )
                    );
                }

                self.stack.pop();

                let runtime_slot = self.slots
                    .get_mut(slot_id.0 as usize)
                    .ok_or_else(|| {
                        RuntimeError::new(
                            format!("Runtime storage missing for slot {}", slot_id.0),
                            index,
                            source
                        )
                    })?;

                *runtime_slot = Some(value);
            }

            Opcode::LoadSlot(slot_id) => {
                let slot = self.program
                    .get_slot(slot_id)
                    .ok_or_else(|| {
                        RuntimeError::new(format!("Invalid slot ID: {}", slot_id.0), index, source)
                    })?;

                let value = self.slots
                    .get(slot_id.0 as usize)
                    .and_then(|value| value.as_ref())
                    .cloned()
                    .ok_or_else(|| {
                        RuntimeError::new(
                            format!("Slot {} is uninitialized", slot_id.0),
                            index,
                            source
                        )
                    })?;

                if value.semantic_type() != slot.ty {
                    return Err(
                        RuntimeError::new(
                            format!(
                                "Runtime type mismatch in slot {}: expected {:?}, found {:?}",
                                slot_id.0,
                                slot.ty,
                                value.semantic_type()
                            ),
                            index,
                            source
                        )
                    );
                }

                self.stack.push(value);
            }

            Opcode::Unary { operator, operand_type } => {
                let value = self.stack
                    .last()
                    .cloned()
                    .ok_or_else(|| {
                        RuntimeError::new("Operand stack underflow during Unary", index, source)
                    })?;

                if value.semantic_type() != operand_type {
                    return Err(
                        RuntimeError::new(
                            "Unary operand type does not match bytecode metadata",
                            index,
                            source
                        )
                    );
                }

                let result = apply_unary(operator, value).map_err(|message|
                    RuntimeError::new(message, index, source)
                )?;

                self.stack.pop();
                self.stack.push(result);
            }

            Opcode::Binary { operator, left_type, right_type } => {
                if self.stack.len() < 2 {
                    return Err(
                        RuntimeError::new("Operand stack underflow during Binary", index, source)
                    );
                }

                let right = self.stack[self.stack.len() - 1].clone();
                let left = self.stack[self.stack.len() - 2].clone();

                if left.semantic_type() != left_type || right.semantic_type() != right_type {
                    return Err(
                        RuntimeError::new(
                            "Binary operand types do not match bytecode metadata",
                            index,
                            source
                        )
                    );
                }

                let result = apply_binary(operator, left, right).map_err(|message|
                    RuntimeError::new(message, index, source)
                )?;

                self.stack.pop();
                self.stack.pop();
                self.stack.push(result);
            }

            Opcode::Print { value_type } => {
                let value = self.stack
                    .last()
                    .cloned()
                    .ok_or_else(|| {
                        RuntimeError::new("Operand stack underflow during Print", index, source)
                    })?;

                if value.semantic_type() != value_type {
                    return Err(
                        RuntimeError::new(
                            format!(
                                "Print type mismatch: expected {:?}, found {:?}",
                                value_type,
                                value.semantic_type()
                            ),
                            index,
                            source
                        )
                    );
                }

                self.stack.pop();
                self.output.push(value.to_string());
            }

            Opcode::Jump { target } => {
                if target.0 > self.program.instructions.len() {
                    return Err(
                        RuntimeError::new(
                            format!("Invalid jump target: {}", target.0),
                            index,
                            source
                        )
                    );
                }

                self.instruction_pointer = target.0;
                return Ok(true);
            }

            Opcode::JumpIfFalse { target } => {
                let condition = self.stack
                    .last()
                    .cloned()
                    .ok_or_else(|| {
                        RuntimeError::new(
                            "Operand stack underflow during JumpIfFalse",
                            index,
                            source
                        )
                    })?;

                let condition = match condition {
                    RuntimeValue::Boolean(value) => value,
                    _ => {
                        return Err(
                            RuntimeError::new("JumpIfFalse requires a Boolean value", index, source)
                        );
                    }
                };

                if target.0 > self.program.instructions.len() {
                    return Err(
                        RuntimeError::new(
                            format!("Invalid jump target: {}", target.0),
                            index,
                            source
                        )
                    );
                }

                self.stack.pop();

                if !condition {
                    self.instruction_pointer = target.0;
                    return Ok(true);
                }
            }

            _ => {
                return Err(
                    RuntimeError::new("Instruction is not supported by the VM yet", index, source)
                );
            }
        }

        Ok(false)
    }
}

fn apply_unary(operator: UnaryOp, value: RuntimeValue) -> Result<RuntimeValue, String> {
    match (operator, value) {
        (UnaryOp::Negate, RuntimeValue::Integer(value)) =>
            value
                .checked_neg()
                .map(RuntimeValue::Integer)
                .ok_or_else(|| "Integer overflow during negation".to_string()),

        (UnaryOp::Negate, RuntimeValue::Float(value)) => Ok(RuntimeValue::Float(-value)),

        (UnaryOp::Not, RuntimeValue::Boolean(value)) => Ok(RuntimeValue::Boolean(!value)),

        _ => Err("Invalid unary operation".to_string()),
    }
}

fn apply_binary(
    operator: BinaryOp,
    left: RuntimeValue,
    right: RuntimeValue
) -> Result<RuntimeValue, String> {
    use BinaryOp::*;

    match (operator, left, right) {
        // Integer arithmetic
        (Add, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) =>
            a
                .checked_add(b)
                .map(RuntimeValue::Integer)
                .ok_or_else(|| "Integer overflow during addition".to_string()),

        (Subtract, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) =>
            a
                .checked_sub(b)
                .map(RuntimeValue::Integer)
                .ok_or_else(|| "Integer overflow during subtraction".to_string()),

        (Multiply, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) =>
            a
                .checked_mul(b)
                .map(RuntimeValue::Integer)
                .ok_or_else(|| "Integer overflow during multiplication".to_string()),

        (Divide, RuntimeValue::Integer(_), RuntimeValue::Integer(0)) => {
            Err("Division by zero".to_string())
        }

        (Divide, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) =>
            a
                .checked_div(b)
                .map(RuntimeValue::Integer)
                .ok_or_else(|| "Integer overflow during division".to_string()),

        (Modulo, RuntimeValue::Integer(_), RuntimeValue::Integer(0)) => {
            Err("Modulo by zero".to_string())
        }

        (Modulo, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) =>
            a
                .checked_rem(b)
                .map(RuntimeValue::Integer)
                .ok_or_else(|| "Integer overflow during modulo".to_string()),

        // Floating-point arithmetic
        (Add, RuntimeValue::Float(a), RuntimeValue::Float(b)) => Ok(RuntimeValue::Float(a + b)),

        (Subtract, RuntimeValue::Float(a), RuntimeValue::Float(b)) => {
            Ok(RuntimeValue::Float(a - b))
        }

        (Multiply, RuntimeValue::Float(a), RuntimeValue::Float(b)) => {
            Ok(RuntimeValue::Float(a * b))
        }

        (Divide, RuntimeValue::Float(_), RuntimeValue::Float(b)) if b == 0.0 => {
            Err("Division by zero".to_string())
        }

        (Divide, RuntimeValue::Float(a), RuntimeValue::Float(b)) => Ok(RuntimeValue::Float(a / b)),

        // String concatenation. Convert either non-string operand to text.
        (Add, RuntimeValue::String(a), b) => Ok(RuntimeValue::String(a + &b.to_string())),
        (Add, a, RuntimeValue::String(b)) => Ok(RuntimeValue::String(a.to_string() + &b)),

        // Equality
        (Equal, a, b) => Ok(RuntimeValue::Boolean(a == b)),

        (NotEqual, a, b) => Ok(RuntimeValue::Boolean(a != b)),

        // Integer comparisons
        (Less, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => {
            Ok(RuntimeValue::Boolean(a < b))
        }

        (Greater, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => {
            Ok(RuntimeValue::Boolean(a > b))
        }

        (LessEqual, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => {
            Ok(RuntimeValue::Boolean(a <= b))
        }

        (GreaterEqual, RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => {
            Ok(RuntimeValue::Boolean(a >= b))
        }

        // Floating-point comparisons
        (Less, RuntimeValue::Float(a), RuntimeValue::Float(b)) => Ok(RuntimeValue::Boolean(a < b)),

        (Greater, RuntimeValue::Float(a), RuntimeValue::Float(b)) => {
            Ok(RuntimeValue::Boolean(a > b))
        }

        (LessEqual, RuntimeValue::Float(a), RuntimeValue::Float(b)) => {
            Ok(RuntimeValue::Boolean(a <= b))
        }

        (GreaterEqual, RuntimeValue::Float(a), RuntimeValue::Float(b)) => {
            Ok(RuntimeValue::Boolean(a >= b))
        }

        // Logical operations
        (And, RuntimeValue::Boolean(a), RuntimeValue::Boolean(b)) => {
            Ok(RuntimeValue::Boolean(a && b))
        }

        (Or, RuntimeValue::Boolean(a), RuntimeValue::Boolean(b)) => {
            Ok(RuntimeValue::Boolean(a || b))
        }

        _ => Err("Invalid binary operation or operand types".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::bytecode::instruction::BytecodeInstruction;
    use crate::bytecode::program::{ Slot, SlotId, SlotKind };
    use crate::lexer::token::Literal;
    use crate::parser::ast::{ NodeId, Position, Span };
    use crate::semantic::symbol_table::SymbolId;
    use crate::semantic::types::SemanticType;

    fn test_source() -> BytecodeSource {
        BytecodeSource {
            ir_instruction_index: 0,
            node_id: NodeId(0),
            span: Span::new(Position { line: 1, column: 1 }, Position { line: 1, column: 2 }),
        }
    }

    fn instruction(opcode: Opcode) -> BytecodeInstruction {
        BytecodeInstruction {
            opcode,
            source: test_source(),
        }
    }

    fn program_with_integer_slot() -> BytecodeProgram {
        let mut program = BytecodeProgram::default();

        program.slots.push(Slot {
            id: SlotId(0),
            kind: SlotKind::Variable(SymbolId(0)),
            ty: SemanticType::Int,
        });

        program
    }

    #[test]
    fn test_push_constant() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(instruction(Opcode::PushConstant(Literal::Integer(42))));

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());
        assert_eq!(vm.stack, vec![RuntimeValue::Integer(42)]);
        assert_eq!(vm.instruction_pointer(), 1);
    }

    #[test]
    fn test_store_and_load_slot() {
        let mut program = program_with_integer_slot();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Integer(42))),
            instruction(Opcode::StoreSlot(SlotId(0))),
            instruction(Opcode::LoadSlot(SlotId(0)))
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());
        assert_eq!(vm.stack, vec![RuntimeValue::Integer(42)]);
        assert_eq!(vm.slots[0], Some(RuntimeValue::Integer(42)));
    }

    #[test]
    fn test_load_uninitialized_slot() {
        let mut program = program_with_integer_slot();

        program.instructions.push(instruction(Opcode::LoadSlot(SlotId(0))));

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("uninitialized"));
        assert_eq!(error.instruction_index, 0);
    }

    #[test]
    fn test_store_slot_with_empty_stack() {
        let mut program = program_with_integer_slot();

        program.instructions.push(instruction(Opcode::StoreSlot(SlotId(0))));

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("stack underflow"));
    }

    #[test]
    fn test_invalid_slot_id() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(instruction(Opcode::LoadSlot(SlotId(99))));

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("Invalid slot ID"));
    }

    #[test]
    fn test_store_rejects_type_mismatch() {
        let mut program = program_with_integer_slot();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::String("wrong type".to_string()))),
            instruction(Opcode::StoreSlot(SlotId(0)))
        ];

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("Type mismatch"));
        assert_eq!(vm.stack_depth(), 1);
    }

    #[test]
    fn test_integer_addition() {
        let result = apply_binary(
            BinaryOp::Add,
            RuntimeValue::Integer(10),
            RuntimeValue::Integer(5)
        );

        assert_eq!(result, Ok(RuntimeValue::Integer(15)));
    }

    #[test]
    fn test_integer_division() {
        let result = apply_binary(
            BinaryOp::Divide,
            RuntimeValue::Integer(20),
            RuntimeValue::Integer(4)
        );

        assert_eq!(result, Ok(RuntimeValue::Integer(5)));
    }

    #[test]
    fn test_division_by_zero() {
        let result = apply_binary(
            BinaryOp::Divide,
            RuntimeValue::Integer(10),
            RuntimeValue::Integer(0)
        );

        assert!(result.unwrap_err().contains("Division by zero"));
    }

    #[test]
    fn test_integer_overflow() {
        let result = apply_binary(
            BinaryOp::Add,
            RuntimeValue::Integer(i64::MAX),
            RuntimeValue::Integer(1)
        );

        assert!(result.unwrap_err().contains("overflow"));
    }

    #[test]
    fn test_unary_negation() {
        let result = apply_unary(UnaryOp::Negate, RuntimeValue::Integer(10));

        assert_eq!(result, Ok(RuntimeValue::Integer(-10)));
    }

    #[test]
    fn test_logical_not() {
        let result = apply_unary(UnaryOp::Not, RuntimeValue::Boolean(true));

        assert_eq!(result, Ok(RuntimeValue::Boolean(false)));
    }

    #[test]
    fn test_comparison() {
        let result = apply_binary(
            BinaryOp::Greater,
            RuntimeValue::Integer(10),
            RuntimeValue::Integer(5)
        );

        assert_eq!(result, Ok(RuntimeValue::Boolean(true)));
    }

    #[test]
    fn test_string_concatenation() {
        let result = apply_binary(
            BinaryOp::Add,
            RuntimeValue::String("Hello".to_string()),
            RuntimeValue::String(" NEXUS".to_string())
        );

        assert_eq!(result, Ok(RuntimeValue::String("Hello NEXUS".to_string())));
    }

    #[test]
    fn test_string_concatenation_with_integer() {
        assert_eq!(
            apply_binary(
                BinaryOp::Add,
                RuntimeValue::String("hello ".into()),
                RuntimeValue::Integer(10)
            ),
            Ok(RuntimeValue::String("hello 10".into()))
        );
        assert_eq!(
            apply_binary(
                BinaryOp::Add,
                RuntimeValue::Integer(10),
                RuntimeValue::String(" items".into())
            ),
            Ok(RuntimeValue::String("10 items".into()))
        );
    }

    #[test]
    fn test_string_concatenation_with_float_and_bool() {
        assert_eq!(
            apply_binary(
                BinaryOp::Add,
                RuntimeValue::String("price: ".into()),
                RuntimeValue::Float(2.5)
            ),
            Ok(RuntimeValue::String("price: 2.5".into()))
        );
        assert_eq!(
            apply_binary(
                BinaryOp::Add,
                RuntimeValue::Boolean(true),
                RuntimeValue::String(" is ready".into())
            ),
            Ok(RuntimeValue::String("true is ready".into()))
        );
    }

    #[test]
    fn test_logical_and() {
        let result = apply_binary(
            BinaryOp::And,
            RuntimeValue::Boolean(true),
            RuntimeValue::Boolean(false)
        );

        assert_eq!(result, Ok(RuntimeValue::Boolean(false)));
    }

    #[test]
    fn test_print_integer() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Integer(42))),
            instruction(Opcode::Print {
                value_type: SemanticType::Int,
            })
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());
        assert_eq!(vm.output(), &["42"]);
        assert_eq!(vm.stack_depth(), 0);
    }

    #[test]
    fn test_print_string() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::String("Hello NEXUS".to_string()))),
            instruction(Opcode::Print {
                value_type: SemanticType::String,
            })
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());
        assert_eq!(vm.output(), &["Hello NEXUS"]);
    }

    #[test]
    fn test_print_boolean() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Boolean(true))),
            instruction(Opcode::Print {
                value_type: SemanticType::Bool,
            })
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());
        assert_eq!(vm.output(), &["true"]);
    }

    #[test]
    fn test_print_with_empty_stack() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(
            instruction(Opcode::Print {
                value_type: SemanticType::Int,
            })
        );

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("stack underflow"));
    }

    #[test]
    fn test_print_type_mismatch() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Boolean(true))),
            instruction(Opcode::Print {
                value_type: SemanticType::Int,
            })
        ];

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("Print type mismatch"));
        assert_eq!(vm.stack_depth(), 1);
    }

    #[test]
    fn test_unconditional_jump() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::Jump {
                target: InstructionIndex(2),
            }),
            instruction(Opcode::PushConstant(Literal::Integer(10))),
            instruction(Opcode::PushConstant(Literal::Integer(20)))
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());

        // Instruction 1 was skipped.
        assert_eq!(vm.stack, vec![RuntimeValue::Integer(20)]);
    }

    #[test]
    fn test_conditional_jump_when_false() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Boolean(false))),
            instruction(Opcode::JumpIfFalse {
                target: InstructionIndex(3),
            }),
            instruction(Opcode::PushConstant(Literal::Integer(10))),
            instruction(Opcode::PushConstant(Literal::Integer(20)))
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());

        // The false condition caused instruction 2 to be skipped.
        assert_eq!(vm.stack, vec![RuntimeValue::Integer(20)]);
    }

    #[test]
    fn test_conditional_jump_when_true() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Boolean(true))),
            instruction(Opcode::JumpIfFalse {
                target: InstructionIndex(3),
            }),
            instruction(Opcode::PushConstant(Literal::Integer(10))),
            instruction(Opcode::PushConstant(Literal::Integer(20)))
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());

        // The true condition continued to the next instruction.
        assert_eq!(vm.stack, vec![RuntimeValue::Integer(10), RuntimeValue::Integer(20)]);
    }

    #[test]
    fn test_jump_to_end_terminates_execution() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::Jump {
                target: InstructionIndex(2),
            }),
            instruction(Opcode::PushConstant(Literal::Integer(10)))
        ];

        let mut vm = VirtualMachine::new(&program);

        assert!(vm.run().is_ok());
        assert_eq!(vm.stack_depth(), 0);
        assert_eq!(vm.instruction_pointer(), 2);
    }

    #[test]
    fn test_jump_if_false_rejects_non_boolean() {
        let mut program = BytecodeProgram::default();

        program.instructions = vec![
            instruction(Opcode::PushConstant(Literal::Integer(10))),
            instruction(Opcode::JumpIfFalse {
                target: InstructionIndex(2),
            })
        ];

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("requires a Boolean"));
    }

    #[test]
    fn test_jump_if_false_stack_underflow() {
        let mut program = BytecodeProgram::default();

        program.instructions.push(
            instruction(Opcode::JumpIfFalse {
                target: InstructionIndex(0),
            })
        );

        let mut vm = VirtualMachine::new(&program);

        let error = vm.run().unwrap_err();

        assert!(error.message.contains("stack underflow"));
    }
}
