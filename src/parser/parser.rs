use crate::lexer::token::{Literal, Token, TokenKind};
use crate::parser::ast::{
    BinaryOp, Expr, ExprKind, IncrementOp, NodeId, Position, Program, Span, Stmt, StmtKind, Type,
    UnaryOp,
};
use crate::parser::error::ParseError;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    errors: Vec<ParseError>,
    next_node_id: u32,
}

impl Parser {
    pub fn new(mut tokens: Vec<Token>) -> Self {
        // Ensure that the parser always has an EOF token.
        if tokens.last().map(|token| &token.kind) != Some(&TokenKind::Eof) {
            let (line, column) = tokens
                .last()
                .map(|token| (token.line, token.column + token.lexeme.len()))
                .unwrap_or((1, 1));

            tokens.push(Token {
                kind: TokenKind::Eof,
                lexeme: String::new(),
                literal: None,
                line,
                column,
            });
        }

        Self {
            tokens,
            current: 0,
            errors: Vec::new(),
            next_node_id: 0,
        }
    }

    // Returns the current token without consuming it.
    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    // Returns the previously consumed token.
    fn previous(&self) -> Option<&Token> {
        self.current.checked_sub(1).map(|index| &self.tokens[index])
    }

    // Checks whether we have reached the end of the source.
    fn is_at_end(&self) -> bool {
        self.peek().kind == TokenKind::Eof
    }

    // Consumes the current token and moves forward.
    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }

        self.previous().expect("No previous token after advance")
    }

    // Checks the current token without consuming it.
    fn check(&self, kind: &TokenKind) -> bool {
        &self.peek().kind == kind
    }

    // Consumes a token if it matches one of the supplied kinds.
    fn matches(&mut self, kinds: &[TokenKind]) -> bool {
        for kind in kinds {
            if self.check(kind) {
                self.advance();
                return true;
            }
        }

        false
    }

    // Gives access to accumulated parser errors.
    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }

    // Creates an error using the current token.
    fn report_error(&mut self, message: String, expected: Vec<TokenKind>) {
        let token = self.peek();

        self.errors.push(ParseError::new(
            message,
            token.line,
            token.column,
            expected,
            token.kind.clone(),
            token.lexeme.clone(),
        ));
    }

    pub fn parse_program(&mut self) -> Program {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            let statement_start = self.current;

            // A closing brace is only valid inside a block.
            if self.check(&TokenKind::RightBrace) {
                self.report_error(
                    "Unexpected '}' outside a block.".to_string(),
                    vec![TokenKind::Let, TokenKind::Print, TokenKind::Eof],
                );

                self.advance();
                continue;
            }

            if let Some(statement) = self.parse_statement() {
                statements.push(statement);
            } else {
                self.synchronize(statement_start);
            }
        }

        Program { statements }
    }

    fn parse_statement(&mut self) -> Option<Stmt> {
        if self.matches(&[TokenKind::Let]) {
            return self.parse_variable_declaration();
        }

        if self.matches(&[TokenKind::Print]) {
            return self.parse_print_statement();
        }

        if self.matches(&[TokenKind::LeftBrace]) {
            return self.parse_block();
        }

        if self.matches(&[TokenKind::If]) {
            return self.parse_if_statement();
        }

        if self.matches(&[TokenKind::While]) {
            return self.parse_while_statement();
        }

        // Prefix increment/decrement are statements too: ++counter; / --counter;
        if self.matches(&[TokenKind::PlusPlus, TokenKind::MinusMinus]) {
            let operator = self.previous()?.clone();
            return self.parse_prefix_increment_statement(operator);
        }

        if self.check(&TokenKind::Identifier) {
            return self.parse_assignment();
        }

        self.report_error(
            "Expected a statement.".to_string(),
            vec![
                TokenKind::Let,
                TokenKind::Print,
                TokenKind::LeftBrace,
                TokenKind::While,
                TokenKind::If,
                TokenKind::Identifier,
                TokenKind::PlusPlus,
                TokenKind::MinusMinus,
            ],
        );

        None
    }

    // Skips invalid tokens until a safe statement boundary is found.
    fn synchronize(&mut self, statement_start: usize) {
        // Guarantee progress if the failed parser consumed nothing.
        if self.current == statement_start
            && !self.is_at_end()
            && !self.check(&TokenKind::RightBrace)
            && !self.check(&TokenKind::LeftBrace)
        {
            self.advance();
        }

        loop {
            if self.is_at_end() {
                return;
            }

            // A semicolon marks the end of a statement.
            if self.check(&TokenKind::Semicolon) {
                self.advance();
                return;
            }

            // Preserve the closing brace for the block parser.
            if self.check(&TokenKind::RightBrace) {
                return;
            }

            // These tokens can begin another statement.
            if self.check(&TokenKind::Let)
                || self.check(&TokenKind::If)
                || self.check(&TokenKind::While)
                || self.check(&TokenKind::Print)
                || self.check(&TokenKind::LeftBrace)
                || self.check(&TokenKind::PlusPlus)
                || self.check(&TokenKind::MinusMinus)
            {
                return;
            }

            self.advance();
        }
    }

    fn new_node_id(&mut self) -> NodeId {
        let id = NodeId(self.next_node_id);
        self.next_node_id += 1;
        id
    }

    fn consume(&mut self, kind: TokenKind, message: &str) -> Option<Token> {
        if self.check(&kind) {
            Some(self.advance().clone())
        } else {
            self.report_error(message.to_string(), vec![kind]);
            None
        }
    }

    fn parse_type(&mut self) -> Option<Type> {
        match self.peek().kind {
            TokenKind::Int => {
                self.advance();
                Some(Type::Int)
            }

            TokenKind::Float => {
                self.advance();
                Some(Type::Float)
            }

            TokenKind::Bool => {
                self.advance();
                Some(Type::Bool)
            }

            TokenKind::String => {
                self.advance();
                Some(Type::String)
            }

            _ => {
                self.report_error(
                    "Expected a type: int, float, bool, or string.".to_string(),
                    vec![
                        TokenKind::Int,
                        TokenKind::Float,
                        TokenKind::Bool,
                        TokenKind::String,
                    ],
                );

                None
            }
        }
    }

    fn parse_variable_declaration(&mut self) -> Option<Stmt> {
        let start = self.previous()?.clone();

        // let IDENTIFIER
        let name = self.consume(
            TokenKind::Identifier,
            "Expected a variable name after 'let'.",
        )?;

        // :
        self.consume(TokenKind::Colon, "Expected ':' after the variable name.")?;

        // type
        let var_type = self.parse_type()?;

        // =
        self.consume(TokenKind::Assign, "Expected '=' after the variable type.")?;

        // initializer expression
        let initializer = self.parse_expression()?;

        // ;
        let end = self.consume(
            TokenKind::Semicolon,
            "Expected ';' after variable declaration.",
        )?;

        let span = self.make_span(&start, &end);
        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::VariableDeclaration {
                name: name.lexeme,
                var_type,
                initializer,
            },
        })
    }

    fn parse_print_statement(&mut self) -> Option<Stmt> {
        let start = self.previous()?.clone();

        self.consume(TokenKind::LeftParen, "Expected '(' after 'print'.")?;

        let expression = self.parse_expression()?;

        self.consume(
            TokenKind::RightParen,
            "Expected ')' after print expression.",
        )?;

        let end = self.consume(TokenKind::Semicolon, "Expected ';' after print statement.")?;

        let span = self.make_span(&start, &end);
        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::Print { expression },
        })
    }

    fn parse_expression(&mut self) -> Option<Expr> {
        self.parse_logical_or()
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        let token = self.peek().clone();

        match token.kind {
            TokenKind::Integer
            | TokenKind::FloatLiteral
            | TokenKind::BooleanLiteral
            | TokenKind::StringLiteral => {
                let literal = token.literal.clone()?;

                self.advance();

                let span: Span = self.make_span(&token, &token);
                let id = self.new_node_id();

                Some(Expr {
                    id,
                    span,
                    kind: ExprKind::Literal(literal),
                })
            }

            TokenKind::Identifier => {
                self.advance();
                let identifier = self.make_identifier_expr(&token);

                if self.matches(&[TokenKind::PlusPlus, TokenKind::MinusMinus]) {
                    let operator = match &self.previous()?.kind {
                        TokenKind::PlusPlus => IncrementOp::Increment,
                        TokenKind::MinusMinus => IncrementOp::Decrement,
                        _ => unreachable!(),
                    };
                    let end = self.previous()?.clone();
                    let id = self.new_node_id();

                    Some(Expr {
                        id,
                        span: self.make_span(&token, &end),
                        kind: ExprKind::Increment {
                            name: token.lexeme,
                            operator,
                            is_prefix: false,
                        },
                    })
                } else {
                    Some(identifier)
                }
            }

            TokenKind::LeftParen => {
                let start = self.advance().clone();

                let expression = self.parse_expression()?;

                let end = self.consume(TokenKind::RightParen, "Expected ')' after expression.")?;

                let span = self.make_span(&start, &end);
                let id = self.new_node_id();

                Some(Expr {
                    id,
                    span,
                    kind: ExprKind::Grouping(Box::new(expression)),
                })
            }

            _ => {
                self.report_error(
                    "Expected an expression.".to_string(),
                    vec![
                        TokenKind::Integer,
                        TokenKind::FloatLiteral,
                        TokenKind::BooleanLiteral,
                        TokenKind::StringLiteral,
                        TokenKind::Identifier,
                        TokenKind::LeftParen,
                    ],
                );

                None
            }
        }
    }

    fn make_identifier_expr(&mut self, token: &Token) -> Expr {
        let span = self.make_span(token, token);
        let id = self.new_node_id();

        Expr {
            id,
            span,
            kind: ExprKind::Identifier(token.lexeme.clone()),
        }
    }

    fn make_span(&self, start: &Token, end: &Token) -> Span {
        Span::new(
            Position {
                line: start.line,
                column: start.column,
            },
            Position {
                line: end.line,
                column: end.column + end.lexeme.chars().count(),
            },
        )
    }

    fn parse_binary_level(
        &mut self,
        next_level: fn(&mut Self) -> Option<Expr>,
        operators: &[(TokenKind, BinaryOp)],
    ) -> Option<Expr> {
        let mut expression = next_level(self)?;

        loop {
            let operator = operators
                .iter()
                .find(|(kind, _)| self.check(kind))
                .map(|(_, operator)| *operator);

            let Some(operator) = operator else {
                break;
            };

            self.advance();

            let right = next_level(self)?;

            expression = self.make_binary_expr(expression, operator, right);
        }

        Some(expression)
    }

    fn parse_logical_or(&mut self) -> Option<Expr> {
        self.parse_binary_level(Self::parse_logical_and, &[(TokenKind::OrOr, BinaryOp::Or)])
    }

    fn parse_logical_and(&mut self) -> Option<Expr> {
        self.parse_binary_level(Self::parse_equality, &[(TokenKind::AndAnd, BinaryOp::And)])
    }

    fn parse_equality(&mut self) -> Option<Expr> {
        self.parse_binary_level(
            Self::parse_comparison,
            &[
                (TokenKind::EqualEqual, BinaryOp::Equal),
                (TokenKind::BangEqual, BinaryOp::NotEqual),
            ],
        )
    }

    fn parse_comparison(&mut self) -> Option<Expr> {
        self.parse_binary_level(
            Self::parse_term,
            &[
                (TokenKind::Less, BinaryOp::Less),
                (TokenKind::Greater, BinaryOp::Greater),
                (TokenKind::LessEqual, BinaryOp::LessEqual),
                (TokenKind::GreaterEqual, BinaryOp::GreaterEqual),
            ],
        )
    }

    fn parse_term(&mut self) -> Option<Expr> {
        self.parse_binary_level(
            Self::parse_factor,
            &[
                (TokenKind::Plus, BinaryOp::Add),
                (TokenKind::Minus, BinaryOp::Subtract),
            ],
        )
    }

    fn parse_factor(&mut self) -> Option<Expr> {
        self.parse_binary_level(
            Self::parse_unary,
            &[
                (TokenKind::Star, BinaryOp::Multiply),
                (TokenKind::Slash, BinaryOp::Divide),
                (TokenKind::Percent, BinaryOp::Modulo),
            ],
        )
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        if self.matches(&[TokenKind::PlusPlus, TokenKind::MinusMinus]) {
            let start = self.previous()?.clone();
            let name = self
                .consume(
                    TokenKind::Identifier,
                    "Expected a variable name after the increment/decrement operator.",
                )?
                .clone();
            let operator = match &start.kind {
                TokenKind::PlusPlus => IncrementOp::Increment,
                TokenKind::MinusMinus => IncrementOp::Decrement,
                _ => unreachable!(),
            };
            let id = self.new_node_id();

            return Some(Expr {
                id,
                span: self.make_span(&start, &name),
                kind: ExprKind::Increment {
                    name: name.lexeme,
                    operator,
                    is_prefix: true,
                },
            });
        }

        let operator = if self.check(&TokenKind::Minus) {
            Some(UnaryOp::Negate)
        } else if self.check(&TokenKind::Bang) {
            Some(UnaryOp::Not)
        } else {
            None
        };

        if let Some(operator) = operator {
            let start = self.advance().clone();

            let operand = self.parse_unary()?;

            let span = Span::new(
                Position {
                    line: start.line,
                    column: start.column,
                },
                operand.span.end,
            );

            let id = self.new_node_id();

            return Some(Expr {
                id,
                span,
                kind: ExprKind::Unary {
                    operator,
                    operand: Box::new(operand),
                },
            });
        }

        self.parse_primary()
    }

    fn make_binary_expr(&mut self, left: Expr, operator: BinaryOp, right: Expr) -> Expr {
        let span = Span::new(left.span.start, right.span.end);

        let id = self.new_node_id();

        Expr {
            id,
            span,
            kind: ExprKind::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            },
        }
    }

    fn parse_assignment(&mut self) -> Option<Stmt> {
        let name = self.advance().clone();
        let start = name.clone();

        let value = match self.peek().kind {
            // Normal assignment: x = 10;
            TokenKind::Assign => {
                self.advance();
                self.parse_expression()?
            }

            // Compound assignment: x += 10;
            TokenKind::PlusEqual
            | TokenKind::MinusEqual
            | TokenKind::StarEqual
            | TokenKind::SlashEqual
            | TokenKind::PercentEqual => {
                let operator = match self.advance().kind {
                    TokenKind::PlusEqual => BinaryOp::Add,
                    TokenKind::MinusEqual => BinaryOp::Subtract,
                    TokenKind::StarEqual => BinaryOp::Multiply,
                    TokenKind::SlashEqual => BinaryOp::Divide,
                    TokenKind::PercentEqual => BinaryOp::Modulo,
                    _ => unreachable!(),
                };

                let left = self.make_identifier_expr(&name);
                let right = self.parse_expression()?;

                self.make_binary_expr(left, operator, right)
            }

            // Increment/decrement: x++; or x--;
            TokenKind::PlusPlus | TokenKind::MinusMinus => {
                let operator = match self.advance().kind {
                    TokenKind::PlusPlus => BinaryOp::Add,
                    TokenKind::MinusMinus => BinaryOp::Subtract,
                    _ => unreachable!(),
                };

                let left = self.make_identifier_expr(&name);

                let one = Expr {
                    id: self.new_node_id(),
                    span: self.make_span(&name, &name),
                    kind: ExprKind::Literal(Literal::Integer(1)),
                };

                self.make_binary_expr(left, operator, one)
            }

            // Invalid assignment operator
            _ => {
                self.report_error(
                    "Expected an assignment operator after the variable name.".to_string(),
                    vec![
                        TokenKind::Assign,
                        TokenKind::PlusEqual,
                        TokenKind::MinusEqual,
                        TokenKind::StarEqual,
                        TokenKind::SlashEqual,
                        TokenKind::PercentEqual,
                        TokenKind::PlusPlus,
                        TokenKind::MinusMinus,
                    ],
                );

                return None;
            }
        };

        let end = self.consume(TokenKind::Semicolon, "Expected ';' after assignment.")?;

        let span = self.make_span(&start, &end);
        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::Assignment {
                name: name.lexeme,
                value,
            },
        })
    }

    fn parse_prefix_increment_statement(&mut self, operator_token: Token) -> Option<Stmt> {
        let name = self.consume(
            TokenKind::Identifier,
            "Expected a variable name after the increment/decrement operator.",
        )?;

        let operator = match &operator_token.kind {
            TokenKind::PlusPlus => BinaryOp::Add,
            TokenKind::MinusMinus => BinaryOp::Subtract,
            _ => unreachable!(),
        };

        let left = self.make_identifier_expr(&name);
        let one = Expr {
            id: self.new_node_id(),
            span: self.make_span(&name, &name),
            kind: ExprKind::Literal(Literal::Integer(1)),
        };
        let value = self.make_binary_expr(left, operator, one);

        let end = self.consume(
            TokenKind::Semicolon,
            "Expected ';' after increment/decrement statement.",
        )?;

        let span = self.make_span(&operator_token, &end);
        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::Assignment {
                name: name.lexeme,
                value,
            },
        })
    }

    fn parse_block(&mut self) -> Option<Stmt> {
        // The opening brace was already consumed.
        let start = self.previous()?.clone();

        let mut statements = Vec::new();

        while !self.check(&TokenKind::RightBrace) && !self.is_at_end() {
            let statement_start = self.current;

            if let Some(statement) = self.parse_statement() {
                statements.push(statement);
            } else {
                self.synchronize(statement_start);
            }
        }

        // Consume the closing brace.
        // If it is missing, report the error but preserve
        // the statements successfully parsed inside the block.
        let end = match self.consume(TokenKind::RightBrace, "Expected '}' after block.") {
            Some(token) => token,
            None => self.peek().clone(),
        };

        let span = self.make_span(&start, &end);
        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::Block { statements },
        })
    }

    fn parse_if_statement(&mut self) -> Option<Stmt> {
        let start = self.previous()?.clone();

        // Consume '('
        self.consume(TokenKind::LeftParen, "Expected '(' after 'if'.")?;

        // Parse condition
        let condition = self.parse_expression()?;

        // Consume ')'
        self.consume(TokenKind::RightParen, "Expected ')' after if condition.")?;

        // Parse then block
        self.consume(TokenKind::LeftBrace, "Expected '{' before if body.")?;

        let then_branch = Box::new(self.parse_block()?);

        // Parse optional else block
        let else_branch = if self.matches(&[TokenKind::Else]) {
            self.consume(TokenKind::LeftBrace, "Expected '{' before else body.")?;

            Some(Box::new(self.parse_block()?))
        } else {
            None
        };

        // Determine the end of the entire if statement.
        let end = else_branch
            .as_ref()
            .map(|branch| branch.span.end)
            .unwrap_or(then_branch.span.end);

        let span = Span::new(
            Position {
                line: start.line,
                column: start.column,
            },
            end,
        );

        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::If {
                condition,
                then_branch,
                else_branch,
            },
        })
    }

    fn parse_while_statement(&mut self) -> Option<Stmt> {
        let start = self.previous()?.clone();

        // Consume '('
        self.consume(TokenKind::LeftParen, "Expected '(' after 'while'.")?;

        // Parse condition
        let condition = self.parse_expression()?;

        // Consume ')'
        self.consume(TokenKind::RightParen, "Expected ')' after while condition.")?;

        // Consume '{'
        self.consume(TokenKind::LeftBrace, "Expected '{' before while body.")?;

        // Parse loop body
        let body = Box::new(self.parse_block()?);

        let span = Span::new(
            Position {
                line: start.line,
                column: start.column,
            },
            body.span.end,
        );

        let id = self.new_node_id();

        Some(Stmt {
            id,
            span,
            kind: StmtKind::While { condition, body },
        })
    }
}
