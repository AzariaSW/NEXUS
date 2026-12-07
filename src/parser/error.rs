use crate::lexer::token::TokenKind;

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub expected: Vec<TokenKind>,
    pub found: TokenKind,
    pub found_lexeme: String,
}

impl ParseError {
    pub fn new(
        message: String,
        line: usize,
        column: usize,
        expected: Vec<TokenKind>,
        found: TokenKind,
        found_lexeme: String,
    ) -> Self {
        Self {
            message,
            line,
            column,
            expected,
            found,
            found_lexeme,
        }
    }
}
