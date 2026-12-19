use std::collections::HashMap;

use crate::parser::ast::{Expr, ExprKind, IncrementOp, NodeId, Program, Stmt, StmtKind};

use super::error::{SemanticError, SemanticErrorKind};
use super::events::SemanticEvent;
use super::scope::Scope;
use super::symbol_table::{DeclareError, Symbol, SymbolId, SymbolTable};
use super::types::{SemanticType, TypeError};

// ============================================================
// SEMANTIC RESULT
// ============================================================

/// Contains the complete output of semantic analysis.
#[derive(Debug, Clone)]
pub struct SemanticResult {
    pub expression_types: HashMap<NodeId, SemanticType>,
    pub resolved_symbols: HashMap<NodeId, SymbolId>,
    pub declared_symbols: HashMap<NodeId, SymbolId>,
    pub symbols: Vec<Symbol>,
    pub scopes: Vec<Scope>,
    pub events: Vec<SemanticEvent>,
    pub errors: Vec<SemanticError>,
}

// ============================================================
// ANALYZER
// ============================================================

pub struct Analyzer {
    symbol_table: SymbolTable,
    expression_types: HashMap<NodeId, SemanticType>,
    resolved_symbols: HashMap<NodeId, SymbolId>,
    declared_symbols: HashMap<NodeId, SymbolId>,
    events: Vec<SemanticEvent>,
    errors: Vec<SemanticError>,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            symbol_table: SymbolTable::new(),
            expression_types: HashMap::new(),
            resolved_symbols: HashMap::new(),
            declared_symbols: HashMap::new(),
            events: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Analyzes a parsed program.
    ///
    /// Currently supports top-level variable declarations.
    /// Other statement types will be added in subsequent steps.
    pub fn analyze(mut self, program: &Program) -> SemanticResult {
        for statement in &program.statements {
            self.analyze_statement(statement);
        }

        SemanticResult {
            expression_types: self.expression_types,
            resolved_symbols: self.resolved_symbols,
            declared_symbols: self.declared_symbols,
            symbols: self.symbol_table.symbols().to_vec(),
            scopes: self.symbol_table.scopes().to_vec(),
            events: self.events,
            errors: self.errors,
        }
    }

    // --------------------------------------------------------
    // STATEMENT ANALYSIS
    // --------------------------------------------------------

    fn analyze_statement(&mut self, statement: &Stmt) {
        match &statement.kind {
            StmtKind::VariableDeclaration {
                name,
                var_type,
                initializer,
            } => {
                self.analyze_variable_declaration(statement, name, *var_type, initializer);
            }

            StmtKind::Assignment { name, value } => {
                self.analyze_assignment(statement, name, value);
            }

            StmtKind::Print { expression } => {
                // print accepts all four semantic types.
                // We still analyze its expression for errors.
                self.infer_expression(expression);
            }

            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.analyze_condition(condition);

                self.analyze_statement(then_branch);

                if let Some(else_branch) = else_branch {
                    self.analyze_statement(else_branch);
                }
            }

            StmtKind::While { condition, body } => {
                self.analyze_condition(condition);
                self.analyze_statement(body);
            }

            StmtKind::Block { statements } => {
                self.analyze_block(statement, statements);
            }
        }
    }

    fn analyze_assignment(&mut self, statement: &Stmt, name: &str, value: &Expr) {
        // Analyze the right-hand side first.
        // This allows us to detect errors there even if
        // the assignment target is undeclared.
        let value_type = self.infer_expression(value);

        let resolved = self
            .symbol_table
            .resolve(name)
            .map(|symbol| (symbol.id, symbol.ty));

        match resolved {
            Some((symbol_id, expected_type)) => {
                self.resolved_symbols.insert(statement.id, symbol_id);

                self.events.push(SemanticEvent::VariableResolved {
                    symbol_id,
                    name: name.to_string(),
                    node_id: statement.id,
                });

                if let Some(actual_type) = value_type {
                    if actual_type != expected_type {
                        self.report_error(
                            SemanticErrorKind::TypeMismatch {
                                expected: expected_type,
                                actual: actual_type,
                            },
                            statement.id,
                            statement.span.clone(),
                        );
                    }
                }
            }

            None => {
                self.report_error(
                    SemanticErrorKind::UndeclaredVariable {
                        name: name.to_string(),
                    },
                    statement.id,
                    statement.span.clone(),
                );
            }
        }
    }

    fn analyze_condition(&mut self, condition: &Expr) {
        if let Some(actual_type) = self.infer_expression(condition) {
            if actual_type != SemanticType::Bool {
                self.report_error(
                    SemanticErrorKind::NonBooleanCondition {
                        actual: actual_type,
                    },
                    condition.id,
                    condition.span.clone(),
                );
            }
        }
    }

    fn analyze_block(&mut self, statement: &Stmt, statements: &[Stmt]) {
        let parent_scope_id = self.symbol_table.current_scope_id();

        let scope_id = self.symbol_table.enter_scope();

        self.events.push(SemanticEvent::ScopeEntered {
            scope_id,
            parent_scope_id: Some(parent_scope_id),
            node_id: statement.id,
        });

        for child in statements {
            self.analyze_statement(child);
        }

        self.events.push(SemanticEvent::ScopeExited {
            scope_id,
            node_id: statement.id,
        });

        self.symbol_table.exit_scope();
    }

    // --------------------------------------------------------
    // VARIABLE DECLARATIONS
    // --------------------------------------------------------

    fn analyze_variable_declaration(
        &mut self,
        statement: &Stmt,
        name: &str,
        declared_type: crate::parser::ast::Type,
        initializer: &Expr,
    ) {
        let expected = SemanticType::from_declared_type(declared_type);

        // Analyze the initializer BEFORE declaring the variable.
        // This prevents a variable from referencing itself during
        // initialization unless an outer declaration exists.
        let actual = self.infer_expression(initializer);

        if let Some(actual_type) = actual {
            if actual_type != expected {
                self.report_error(
                    SemanticErrorKind::TypeMismatch {
                        expected,
                        actual: actual_type,
                    },
                    statement.id,
                    statement.span.clone(),
                );
            }
        }

        // Even if the initializer has a type error, register the
        // variable using its declared type. This prevents unnecessary
        // "undeclared variable" errors in later statements.
        match self
            .symbol_table
            .declare(name.to_string(), expected, statement.span.clone())
        {
            Ok(symbol_id) => {
                self.declared_symbols.insert(statement.id, symbol_id);

                self.events.push(SemanticEvent::VariableDeclared {
                    symbol_id,
                    name: name.to_string(),
                    ty: expected,
                    scope_id: self.symbol_table.current_scope_id(),
                    node_id: statement.id,
                });
            }

            Err(DeclareError::DuplicateInScope { name, .. }) => {
                self.report_error(
                    SemanticErrorKind::DuplicateDeclaration { name },
                    statement.id,
                    statement.span.clone(),
                );
            }
        }
    }

    // --------------------------------------------------------
    // EXPRESSION TYPE INFERENCE
    // --------------------------------------------------------

    fn infer_expression(&mut self, expression: &Expr) -> Option<SemanticType> {
        let result = match &expression.kind {
            ExprKind::Literal(literal) => Some(SemanticType::from_literal(literal)),

            ExprKind::Identifier(name) => self.resolve_identifier(name, expression),

            ExprKind::Grouping(inner) => self.infer_expression(inner),

            ExprKind::Increment { name, operator, .. } => {
                let resolved = self
                    .symbol_table
                    .resolve(name)
                    .map(|symbol| (symbol.id, symbol.ty));
                match resolved {
                    Some((symbol_id, ty)) => {
                        self.resolved_symbols.insert(expression.id, symbol_id);
                        self.events.push(SemanticEvent::VariableResolved {
                            symbol_id,
                            name: name.clone(),
                            node_id: expression.id,
                        });

                        if ty == SemanticType::Int {
                            Some(SemanticType::Int)
                        } else {
                            self.report_error(
                                SemanticErrorKind::InvalidIncrementOperation {
                                    operator: *operator,
                                    operand: ty,
                                },
                                expression.id,
                                expression.span,
                            );
                            None
                        }
                    }
                    None => {
                        self.report_error(
                            SemanticErrorKind::UndeclaredVariable { name: name.clone() },
                            expression.id,
                            expression.span,
                        );
                        None
                    }
                }
            }

            ExprKind::Unary { operator, operand } => {
                let operand_type = self.infer_expression(operand)?;

                match operand_type.unary_result(*operator) {
                    Ok(result_type) => Some(result_type),

                    Err(TypeError::InvalidUnary { operator, operand }) => {
                        self.report_error(
                            SemanticErrorKind::InvalidUnaryOperation { operator, operand },
                            expression.id,
                            expression.span.clone(),
                        );

                        None
                    }

                    Err(_) => None,
                }
            }

            ExprKind::Binary {
                left,
                operator,
                right,
            } => {
                // Analyze BOTH operands independently.
                // One failing operand must not prevent analysis
                // of the other operand.
                let left_type = self.infer_expression(left);
                let right_type = self.infer_expression(right);

                match (left_type, right_type) {
                    (Some(left_type), Some(right_type)) => {
                        match left_type.binary_result(*operator, right_type) {
                            Ok(result_type) => Some(result_type),

                            Err(TypeError::InvalidBinary {
                                operator,
                                left,
                                right,
                            }) => {
                                self.report_error(
                                    SemanticErrorKind::InvalidBinaryOperation {
                                        operator,
                                        left,
                                        right,
                                    },
                                    expression.id,
                                    expression.span.clone(),
                                );

                                None
                            }

                            Err(_) => None,
                        }
                    }

                    // At least one operand failed.
                    // Avoid generating another misleading type error.
                    _ => None,
                }
            }
        };

        if let Some(ty) = result {
            self.expression_types.insert(expression.id, ty);

            self.events.push(SemanticEvent::ExpressionTyped {
                node_id: expression.id,
                ty,
            });
        }

        result
    }

    // --------------------------------------------------------
    // NAME RESOLUTION
    // --------------------------------------------------------

    fn resolve_identifier(&mut self, name: &str, expression: &Expr) -> Option<SemanticType> {
        // Copy the required information so we can safely mutate
        // the analyzer after looking up the symbol.
        let resolved = self
            .symbol_table
            .resolve(name)
            .map(|symbol| (symbol.id, symbol.ty));

        match resolved {
            Some((symbol_id, ty)) => {
                self.resolved_symbols.insert(expression.id, symbol_id);

                self.events.push(SemanticEvent::VariableResolved {
                    symbol_id,
                    name: name.to_string(),
                    node_id: expression.id,
                });

                Some(ty)
            }

            None => {
                self.report_error(
                    SemanticErrorKind::UndeclaredVariable {
                        name: name.to_string(),
                    },
                    expression.id,
                    expression.span.clone(),
                );

                None
            }
        }
    }

    // --------------------------------------------------------
    // ERROR REPORTING
    // --------------------------------------------------------

    fn report_error(
        &mut self,
        kind: SemanticErrorKind,
        node_id: NodeId,
        span: crate::parser::ast::Span,
    ) {
        self.errors.push(SemanticError {
            kind,
            node_id,
            span,
        });

        self.events.push(SemanticEvent::ErrorReported { node_id });
    }
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::token::Literal;
    use crate::parser::ast::{BinaryOp, Position, Span, Type};

    fn test_span() -> Span {
        Span {
            start: Position { line: 1, column: 1 },
            end: Position {
                line: 1,
                column: 10,
            },
        }
    }

    fn literal_expr(id: u32, literal: Literal) -> Expr {
        Expr {
            id: NodeId(id),
            span: test_span(),
            kind: ExprKind::Literal(literal),
        }
    }

    fn declaration(id: u32, name: &str, var_type: Type, initializer: Expr) -> Stmt {
        Stmt {
            id: NodeId(id),
            span: test_span(),
            kind: StmtKind::VariableDeclaration {
                name: name.to_string(),
                var_type,
                initializer,
            },
        }
    }

    #[test]
    fn test_valid_integer_declaration() {
        let program = Program {
            statements: vec![declaration(
                0,
                "age",
                Type::Int,
                literal_expr(1, Literal::Integer(20)),
            )],
        };

        let result = Analyzer::new().analyze(&program);

        assert!(result.errors.is_empty());
        assert_eq!(result.symbols.len(), 1);
        assert_eq!(result.symbols[0].name, "age");
        assert_eq!(result.symbols[0].ty, SemanticType::Int);
        assert_eq!(
            result.expression_types.get(&NodeId(1)),
            Some(&SemanticType::Int)
        );
    }

    #[test]
    fn test_initializer_type_mismatch() {
        let program = Program {
            statements: vec![declaration(
                0,
                "age",
                Type::Int,
                literal_expr(1, Literal::Float(20.5)),
            )],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::TypeMismatch {
                expected: SemanticType::Int,
                actual: SemanticType::Float,
            }
        ));

        // The variable is still registered for later analysis.
        assert_eq!(result.symbols.len(), 1);
    }

    #[test]
    fn test_undeclared_variable_in_initializer() {
        let program = Program {
            statements: vec![declaration(
                0,
                "age",
                Type::Int,
                Expr {
                    id: NodeId(1),
                    span: test_span(),
                    kind: ExprKind::Identifier("missing".into()),
                },
            )],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::UndeclaredVariable { name }
                if name == "missing"
        ));
    }

    #[test]
    fn test_reference_to_previous_declaration() {
        let program = Program {
            statements: vec![
                declaration(0, "age", Type::Int, literal_expr(1, Literal::Integer(20))),
                declaration(
                    2,
                    "years",
                    Type::Int,
                    Expr {
                        id: NodeId(3),
                        span: test_span(),
                        kind: ExprKind::Identifier("age".into()),
                    },
                ),
            ],
        };

        let result = Analyzer::new().analyze(&program);

        assert!(result.errors.is_empty());
        assert_eq!(result.symbols.len(), 2);
        assert!(result.resolved_symbols.contains_key(&NodeId(3)));
    }

    #[test]
    fn test_self_reference_without_outer_declaration() {
        let program = Program {
            statements: vec![declaration(
                0,
                "age",
                Type::Int,
                Expr {
                    id: NodeId(1),
                    span: test_span(),
                    kind: ExprKind::Identifier("age".into()),
                },
            )],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::UndeclaredVariable { name }
                if name == "age"
        ));
    }

    #[test]
    fn test_assignment_with_correct_type() {
        let program = Program {
            statements: vec![
                declaration(0, "age", Type::Int, literal_expr(1, Literal::Integer(20))),
                Stmt {
                    id: NodeId(2),
                    span: test_span(),
                    kind: StmtKind::Assignment {
                        name: "age".into(),
                        value: literal_expr(3, Literal::Integer(25)),
                    },
                },
            ],
        };

        let result = Analyzer::new().analyze(&program);

        assert!(result.errors.is_empty());
        assert_eq!(result.symbols.len(), 1);
        assert!(result.resolved_symbols.contains_key(&NodeId(2)));
    }

    #[test]
    fn test_assignment_type_mismatch() {
        let program = Program {
            statements: vec![
                declaration(0, "age", Type::Int, literal_expr(1, Literal::Integer(20))),
                Stmt {
                    id: NodeId(2),
                    span: test_span(),
                    kind: StmtKind::Assignment {
                        name: "age".into(),
                        value: literal_expr(3, Literal::String("hello".into())),
                    },
                },
            ],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::TypeMismatch {
                expected: SemanticType::Int,
                actual: SemanticType::String,
            }
        ));
    }

    #[test]
    fn test_undeclared_assignment_target() {
        let program = Program {
            statements: vec![Stmt {
                id: NodeId(0),
                span: test_span(),
                kind: StmtKind::Assignment {
                    name: "unknown".into(),
                    value: literal_expr(1, Literal::Integer(10)),
                },
            }],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::UndeclaredVariable { name }
                if name == "unknown"
        ));
    }

    #[test]
    fn test_non_boolean_if_condition() {
        let program = Program {
            statements: vec![Stmt {
                id: NodeId(0),
                span: test_span(),
                kind: StmtKind::If {
                    condition: literal_expr(1, Literal::Integer(10)),
                    then_branch: Box::new(Stmt {
                        id: NodeId(2),
                        span: test_span(),
                        kind: StmtKind::Block { statements: vec![] },
                    }),
                    else_branch: None,
                },
            }],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::NonBooleanCondition {
                actual: SemanticType::Int,
            }
        ));
    }

    #[test]
    fn test_block_scope_visibility() {
        let program = Program {
            statements: vec![
                declaration(
                    0,
                    "score",
                    Type::Int,
                    literal_expr(1, Literal::Integer(100)),
                ),
                Stmt {
                    id: NodeId(2),
                    span: test_span(),
                    kind: StmtKind::Block {
                        statements: vec![declaration(
                            3,
                            "bonus",
                            Type::Int,
                            literal_expr(4, Literal::Integer(20)),
                        )],
                    },
                },
                Stmt {
                    id: NodeId(5),
                    span: test_span(),
                    kind: StmtKind::Print {
                        expression: Expr {
                            id: NodeId(6),
                            span: test_span(),
                            kind: ExprKind::Identifier("bonus".into()),
                        },
                    },
                },
            ],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 1);

        assert!(matches!(
            &result.errors[0].kind,
            SemanticErrorKind::UndeclaredVariable { name }
                if name == "bonus"
        ));

        assert_eq!(result.scopes.len(), 2);
    }

    #[test]
    fn test_error_recovery_checks_both_binary_operands() {
        let program = Program {
            statements: vec![declaration(
                0,
                "result",
                Type::Int,
                Expr {
                    id: NodeId(1),
                    span: test_span(),
                    kind: ExprKind::Binary {
                        left: Box::new(Expr {
                            id: NodeId(2),
                            span: test_span(),
                            kind: ExprKind::Identifier("unknown".into()),
                        }),
                        operator: BinaryOp::Add,
                        right: Box::new(Expr {
                            id: NodeId(3),
                            span: test_span(),
                            kind: ExprKind::Identifier("missing".into()),
                        }),
                    },
                },
            )],
        };

        let result = Analyzer::new().analyze(&program);

        assert_eq!(result.errors.len(), 2);
    }

    #[test]
    fn test_declaration_symbol_mapping() {
        let program = Program {
            statements: vec![declaration(
                0,
                "age",
                Type::Int,
                literal_expr(1, Literal::Integer(20)),
            )],
        };

        let result = Analyzer::new().analyze(&program);

        assert!(result.errors.is_empty());

        let symbol_id = result
            .declared_symbols
            .get(&NodeId(0))
            .expect("Declaration should have a symbol mapping");

        assert_eq!(*symbol_id, result.symbols[0].id);
        assert_eq!(result.symbols[0].name, "age");
    }
}
