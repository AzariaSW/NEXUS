use crate::parser::ast::{Expr, ExprKind, NodeId, Program, Stmt, StmtKind};

use crate::semantic::analyzer::SemanticResult;

use super::error::IrError;
use super::instruction::{InstructionKind, IrInstruction, SourceInfo};
use super::operand::{Operand, Place, TempId};
use super::program::{IrGenerationResult, IrProgram};

/// Converts AST expressions into Three-Address Code.
pub struct IrGenerator<'a> {
    semantic: &'a SemanticResult,
    program: IrProgram,
    next_temp_id: u32,
}

impl<'a> IrGenerator<'a> {
    pub fn new(semantic: &'a SemanticResult) -> Self {
        Self {
            semantic,
            program: IrProgram::default(),
            next_temp_id: 0,
        }
    }

    /// Generates IR for every top-level statement.
    /// A failed statement is recorded as an error, and generation continues.
    pub fn generate_program(mut self, program: &Program) -> IrGenerationResult {
        let mut errors = Vec::new();

        for statement in &program.statements {
            if let Err(error) = self.generate_statement(statement) {
                errors.push(error);
            }
        }

        IrGenerationResult {
            program: self.program,
            errors,
        }
    }

    /// Generates IR for one statement.
    /// If generation fails, all changes made by that statement are rolled back.
    pub fn generate_statement(&mut self, statement: &Stmt) -> Result<(), IrError> {
        let instruction_count = self.program.instructions.len();
        let previous_temp_id = self.next_temp_id;

        match self.generate_statement_inner(statement) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.program.instructions.truncate(instruction_count);

                self.program
                    .temporary_types
                    .retain(|temp_id, _| temp_id.0 < previous_temp_id);

                self.next_temp_id = previous_temp_id;

                Err(error)
            }
        }
    }

    fn generate_statement_inner(&mut self, statement: &Stmt) -> Result<(), IrError> {
        match &statement.kind {
            StmtKind::VariableDeclaration { initializer, .. } => {
                // Generate the initializer first.
                let source = self.generate_expression(initializer)?;

                // Find the SymbolId assigned to this declaration.
                let symbol_id = self
                    .semantic
                    .declared_symbols
                    .get(&statement.id)
                    .copied()
                    .ok_or_else(|| {
                        IrError::new(
                            "Missing declared symbol for variable declaration",
                            statement.id,
                            statement.span,
                        )
                    })?;

                self.emit(
                    statement.id,
                    statement.span,
                    InstructionKind::Move {
                        destination: Place::Variable(symbol_id),
                        source,
                    },
                );
            }

            StmtKind::Assignment { value, .. } => {
                // Generate the right-hand side first.
                let source = self.generate_expression(value)?;

                // Resolve the variable being assigned.
                let symbol_id = self
                    .semantic
                    .resolved_symbols
                    .get(&statement.id)
                    .copied()
                    .ok_or_else(|| {
                        IrError::new(
                            "Missing resolved symbol for assignment",
                            statement.id,
                            statement.span,
                        )
                    })?;

                self.emit(
                    statement.id,
                    statement.span,
                    InstructionKind::Move {
                        destination: Place::Variable(symbol_id),
                        source,
                    },
                );
            }

            StmtKind::Print { expression } => {
                let value = self.generate_expression(expression)?;

                self.emit(
                    statement.id,
                    statement.span,
                    InstructionKind::Print { value },
                );
            }

            // We'll implement these when we introduce control-flow IR.
            StmtKind::If { .. } | StmtKind::While { .. } | StmtKind::Block { .. } => {
                return Err(IrError::new(
                    "This statement type is not supported by IR generation yet",
                    statement.id,
                    statement.span,
                ));
            }
        }

        Ok(())
    }

    /// Generates IR for one expression.
    ///
    /// If generation fails, instructions and temporaries produced
    /// during this expression are rolled back.
    pub fn generate_expression(&mut self, expression: &Expr) -> Result<Operand, IrError> {
        let instruction_count = self.program.instructions.len();
        let previous_temp_id = self.next_temp_id;

        match self.generate_expression_inner(expression) {
            Ok(operand) => Ok(operand),

            Err(error) => {
                self.program.instructions.truncate(instruction_count);

                self.program
                    .temporary_types
                    .retain(|temp_id, _| temp_id.0 < previous_temp_id);

                self.next_temp_id = previous_temp_id;

                Err(error)
            }
        }
    }

    fn generate_expression_inner(&mut self, expression: &Expr) -> Result<Operand, IrError> {
        match &expression.kind {
            ExprKind::Literal(literal) => Ok(Operand::Constant(literal.clone())),

            ExprKind::Identifier(_) => {
                let symbol_id = self
                    .semantic
                    .resolved_symbols
                    .get(&expression.id)
                    .copied()
                    .ok_or_else(|| {
                        IrError::new(
                            "Missing resolved symbol for identifier",
                            expression.id,
                            expression.span,
                        )
                    })?;

                Ok(Operand::Variable(symbol_id))
            }

            ExprKind::Grouping(inner) => self.generate_expression(inner),

            ExprKind::Unary { operator, operand } => {
                let operand = self.generate_expression(operand)?;
                let destination = self.create_temporary(expression)?;

                self.emit(
                    expression.id,
                    expression.span,
                    InstructionKind::Unary {
                        destination,
                        operator: *operator,
                        operand,
                    },
                );

                Ok(Operand::Temporary(destination))
            }

            ExprKind::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.generate_expression(left)?;
                let right = self.generate_expression(right)?;
                let destination = self.create_temporary(expression)?;

                self.emit(
                    expression.id,
                    expression.span,
                    InstructionKind::Binary {
                        destination,
                        left,
                        operator: *operator,
                        right,
                    },
                );

                Ok(Operand::Temporary(destination))
            }
        }
    }

    /// Allocates a temporary and records its semantic type.
    fn create_temporary(&mut self, expression: &Expr) -> Result<TempId, IrError> {
        let ty = self
            .semantic
            .expression_types
            .get(&expression.id)
            .copied()
            .ok_or_else(|| {
                IrError::new(
                    "Missing semantic type for expression",
                    expression.id,
                    expression.span,
                )
            })?;

        let temp_id = TempId(self.next_temp_id);

        self.next_temp_id = self.next_temp_id.checked_add(1).ok_or_else(|| {
            IrError::new(
                "Temporary ID limit exceeded",
                expression.id,
                expression.span,
            )
        })?;

        self.program.temporary_types.insert(temp_id, ty);

        Ok(temp_id)
    }

    fn emit(&mut self, node_id: NodeId, span: crate::parser::ast::Span, kind: InstructionKind) {
        self.program.instructions.push(IrInstruction {
            kind,
            source: SourceInfo { node_id, span },
        });
    }

    pub fn into_program(self) -> IrProgram {
        self.program
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashMap;

    use crate::lexer::token::Literal;
    use crate::parser::ast::{
        BinaryOp, Expr, ExprKind, NodeId, Position, Span, Stmt, StmtKind, Type,
    };
    use crate::semantic::analyzer::SemanticResult;
    use crate::semantic::symbol_table::SymbolId;
    use crate::semantic::types::SemanticType;

    fn test_span() -> Span {
        Span {
            start: Position { line: 1, column: 1 },
            end: Position {
                line: 1,
                column: 10,
            },
        }
    }

    fn literal(id: u32, value: i64) -> Expr {
        Expr {
            id: NodeId(id),
            span: test_span(),
            kind: ExprKind::Literal(Literal::Integer(value)),
        }
    }

    fn semantic_result(expression_types: HashMap<NodeId, SemanticType>) -> SemanticResult {
        SemanticResult {
            expression_types,
            resolved_symbols: HashMap::new(),
            declared_symbols: HashMap::new(),
            symbols: vec![],
            scopes: vec![],
            events: vec![],
            errors: vec![],
        }
    }

    #[test]
    fn test_literal_generates_constant_operand() {
        let semantic = semantic_result(HashMap::new());
        let mut generator = IrGenerator::new(&semantic);

        let expression = literal(0, 42);

        let result = generator.generate_expression(&expression);

        assert_eq!(result, Ok(Operand::Constant(Literal::Integer(42))));

        assert!(generator.program.instructions.is_empty());
    }

    #[test]
    fn test_binary_expression_respects_precedence() {
        // Represents: 2 + 3 * 4
        let expression = Expr {
            id: NodeId(4),
            span: test_span(),
            kind: ExprKind::Binary {
                left: Box::new(literal(0, 2)),
                operator: BinaryOp::Add,
                right: Box::new(Expr {
                    id: NodeId(3),
                    span: test_span(),
                    kind: ExprKind::Binary {
                        left: Box::new(literal(1, 3)),
                        operator: BinaryOp::Multiply,
                        right: Box::new(literal(2, 4)),
                    },
                }),
            },
        };

        let mut types = HashMap::new();
        types.insert(NodeId(3), SemanticType::Int);
        types.insert(NodeId(4), SemanticType::Int);

        let semantic = semantic_result(types);
        let mut generator = IrGenerator::new(&semantic);

        let result = generator.generate_expression(&expression).unwrap();

        assert_eq!(generator.program.instructions.len(), 2);

        // Multiplication must be generated before addition.
        assert!(matches!(
            generator.program.instructions[0].kind,
            InstructionKind::Binary {
                operator: BinaryOp::Multiply,
                ..
            }
        ));

        assert!(matches!(
            generator.program.instructions[1].kind,
            InstructionKind::Binary {
                operator: BinaryOp::Add,
                ..
            }
        ));

        assert_eq!(result, Operand::Temporary(TempId(1)));

        assert_eq!(
            generator.program.temporary_types.get(&TempId(0)),
            Some(&SemanticType::Int)
        );

        assert_eq!(
            generator.program.temporary_types.get(&TempId(1)),
            Some(&SemanticType::Int)
        );
    }

    #[test]
    fn test_failed_expression_rolls_back_generated_instructions() {
        // The inner multiplication has a type, but the outer
        // addition intentionally has no semantic type.
        let expression = Expr {
            id: NodeId(4),
            span: test_span(),
            kind: ExprKind::Binary {
                left: Box::new(literal(0, 2)),
                operator: BinaryOp::Add,
                right: Box::new(Expr {
                    id: NodeId(3),
                    span: test_span(),
                    kind: ExprKind::Binary {
                        left: Box::new(literal(1, 3)),
                        operator: BinaryOp::Multiply,
                        right: Box::new(literal(2, 4)),
                    },
                }),
            },
        };

        let mut types = HashMap::new();
        types.insert(NodeId(3), SemanticType::Int);

        let semantic = semantic_result(types);
        let mut generator = IrGenerator::new(&semantic);

        let result = generator.generate_expression(&expression);

        assert!(result.is_err());
        assert!(generator.program.instructions.is_empty());
        assert!(generator.program.temporary_types.is_empty());
        assert_eq!(generator.next_temp_id, 0);
    }

    #[test]
    fn test_variable_declaration_generates_move() {
        let statement = Stmt {
            id: NodeId(10),
            span: test_span(),
            kind: StmtKind::VariableDeclaration {
                name: "x".to_string(),
                var_type: Type::Int,
                initializer: literal(1, 42),
            },
        };

        let mut semantic = semantic_result(HashMap::new());
        semantic.declared_symbols.insert(NodeId(10), SymbolId(5));

        let result = IrGenerator::new(&semantic).generate_program(&Program {
            statements: vec![statement],
        });

        assert!(result.errors.is_empty());
        assert_eq!(result.program.instructions.len(), 1);

        assert!(matches!(
            result.program.instructions[0].kind,
            InstructionKind::Move {
                destination: Place::Variable(SymbolId(5)),
                source: Operand::Constant(Literal::Integer(42)),
            }
        ));
    }

    #[test]
    fn test_assignment_generates_move() {
        let statement = Stmt {
            id: NodeId(10),
            span: test_span(),
            kind: StmtKind::Assignment {
                name: "x".to_string(),
                value: literal(1, 25),
            },
        };

        let mut semantic = semantic_result(HashMap::new());
        semantic.resolved_symbols.insert(NodeId(10), SymbolId(5));

        let result = IrGenerator::new(&semantic).generate_program(&Program {
            statements: vec![statement],
        });

        assert!(result.errors.is_empty());
        assert_eq!(result.program.instructions.len(), 1);

        assert!(matches!(
            result.program.instructions[0].kind,
            InstructionKind::Move {
                destination: Place::Variable(SymbolId(5)),
                source: Operand::Constant(Literal::Integer(25)),
            }
        ));
    }

    #[test]
    fn test_print_generates_print_instruction() {
        let statement = Stmt {
            id: NodeId(10),
            span: test_span(),
            kind: StmtKind::Print {
                expression: literal(1, 100),
            },
        };

        let semantic = semantic_result(HashMap::new());

        let result = IrGenerator::new(&semantic).generate_program(&Program {
            statements: vec![statement],
        });

        assert!(result.errors.is_empty());
        assert_eq!(result.program.instructions.len(), 1);

        assert!(matches!(
            result.program.instructions[0].kind,
            InstructionKind::Print {
                value: Operand::Constant(Literal::Integer(100)),
            }
        ));
    }

    #[test]
    fn test_generation_continues_after_statement_error() {
        let invalid_declaration = Stmt {
            id: NodeId(10),
            span: test_span(),
            kind: StmtKind::VariableDeclaration {
                name: "x".to_string(),
                var_type: Type::Int,
                initializer: literal(1, 42),
            },
        };

        let valid_print = Stmt {
            id: NodeId(20),
            span: test_span(),
            kind: StmtKind::Print {
                expression: literal(2, 100),
            },
        };

        let semantic = semantic_result(HashMap::new());

        let result = IrGenerator::new(&semantic).generate_program(&Program {
            statements: vec![invalid_declaration, valid_print],
        });

        assert_eq!(result.errors.len(), 1);

        // Only the valid print instruction should remain.
        assert_eq!(result.program.instructions.len(), 1);

        assert!(matches!(
            result.program.instructions[0].kind,
            InstructionKind::Print {
                value: Operand::Constant(Literal::Integer(100)),
            }
        ));
    }
}
