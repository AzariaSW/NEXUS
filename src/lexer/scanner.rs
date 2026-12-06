use super::error::LexError;
use super::token::{Literal, Token, TokenKind};

pub struct ScanResult {
    pub tokens: Vec<Token>,
    pub errors: Vec<LexError>,
}

pub struct Scanner {
    source: Vec<char>,
    start: usize,
    current: usize,

    line: usize,
    column: usize,

    start_line: usize,
    start_column: usize,
}

impl Scanner {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            start: 0,
            current: 0,

            line: 1,
            column: 1,

            start_line: 1,
            start_column: 1,
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn advance(&mut self) -> Option<char> {
        if self.is_at_end() {
            return None;
        }

        let ch = self.source[self.current];
        self.current += 1;

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.current).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.current + 1).copied()
    }

    fn is_alpha(ch: char) -> bool {
        ch.is_ascii_alphabetic() || ch == '_'
    }

    fn is_alpha_numeric(ch: char) -> bool {
        Self::is_alpha(ch) || ch.is_ascii_digit()
    }

    fn identifier(&mut self) {
        while let Some(ch) = self.peek() {
            if Self::is_alpha_numeric(ch) {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn keyword_kind(text: &str) -> TokenKind {
        match text {
            "let" => TokenKind::Let,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "print" => TokenKind::Print,

            "int" => TokenKind::Int,
            "float" => TokenKind::Float,
            "bool" => TokenKind::Bool,
            "string" => TokenKind::String,

            _ => TokenKind::Identifier,
        }
    }

    fn current_lexeme(&self) -> String {
        self.source[self.start..self.current].iter().collect()
    }

    fn make_token(&self, kind: TokenKind) -> Token {
        Token {
            kind,
            lexeme: self.current_lexeme(),
            literal: None,
            line: self.start_line,
            column: self.start_column,
        }
    }

    fn scan_identifier(&mut self) -> Token {
        self.identifier();

        let text = self.current_lexeme();

        match text.as_str() {
            "true" => {
                let mut token = self.make_token(TokenKind::BooleanLiteral);
                token.literal = Some(Literal::Boolean(true));
                token
            }

            "false" => {
                let mut token = self.make_token(TokenKind::BooleanLiteral);
                token.literal = Some(Literal::Boolean(false));
                token
            }

            _ => {
                let kind = Self::keyword_kind(&text);
                self.make_token(kind)
            }
        }
    }

    fn scan_token(&mut self) -> Result<Option<Token>, LexError> {
        let ch = self.advance().unwrap();

        match ch {
            ' ' | '\r' | '\t' | '\n' => Ok(None),

            ch if Self::is_alpha(ch) => Ok(Some(self.scan_identifier())),

            // Operators
            '+' | '-' | '*' | '%' | '=' | '!' | '<' | '>' | '&' | '|' => {
                Ok(Some(self.scan_operator(ch)?))
            }

            // Division and comments
            '/' => self.scan_slash(),

            //literals
            ch if Self::is_digit(ch) => Ok(Some(self.scan_number()?)),
            '"' | '\'' => Ok(Some(self.scan_string(ch)?)),

            // Punctuation
            ':' => Ok(Some(self.make_token(TokenKind::Colon))),
            ';' => Ok(Some(self.make_token(TokenKind::Semicolon))),
            ',' => Ok(Some(self.make_token(TokenKind::Comma))),
            '(' => Ok(Some(self.make_token(TokenKind::LeftParen))),
            ')' => Ok(Some(self.make_token(TokenKind::RightParen))),
            '{' => Ok(Some(self.make_token(TokenKind::LeftBrace))),
            '}' => Ok(Some(self.make_token(TokenKind::RightBrace))),

            _ => Err(LexError::new(
                format!("Unexpected character '{}'", ch),
                self.start_line,
                self.start_column,
            )),
        }
    }

    pub fn scan_tokens(&mut self) -> ScanResult {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        while !self.is_at_end() {
            self.start = self.current;
            self.start_line = self.line;
            self.start_column = self.column;

            match self.scan_token() {
                Ok(Some(token)) => tokens.push(token),

                Ok(None) => {}

                Err(error) => {
                    errors.push(error);
                }
            }
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            lexeme: String::new(),
            literal: None,
            line: self.line,
            column: self.column,
        });

        ScanResult { tokens, errors }
    }

    fn scan_operator(&mut self, ch: char) -> Result<Token, LexError> {
        let next = self.peek();

        let (kind, consume_next) = match (ch, next) {
            // Arithmetic
            ('+', Some('+')) => (TokenKind::PlusPlus, true),
            ('+', Some('=')) => (TokenKind::PlusEqual, true),
            ('-', Some('-')) => (TokenKind::MinusMinus, true),
            ('-', Some('=')) => (TokenKind::MinusEqual, true),
            ('*', Some('=')) => (TokenKind::StarEqual, true),
            ('/', Some('=')) => (TokenKind::SlashEqual, true),
            ('%', Some('=')) => (TokenKind::PercentEqual, true),

            // Comparison
            ('=', Some('=')) => (TokenKind::EqualEqual, true),
            ('!', Some('=')) => (TokenKind::BangEqual, true),
            ('<', Some('=')) => (TokenKind::LessEqual, true),
            ('>', Some('=')) => (TokenKind::GreaterEqual, true),

            // Logical
            ('&', Some('&')) => (TokenKind::AndAnd, true),
            ('|', Some('|')) => (TokenKind::OrOr, true),

            // Single-character operators
            ('+', _) => (TokenKind::Plus, false),
            ('-', _) => (TokenKind::Minus, false),
            ('*', _) => (TokenKind::Star, false),
            ('/', _) => (TokenKind::Slash, false),
            ('%', _) => (TokenKind::Percent, false),
            ('=', _) => (TokenKind::Assign, false),
            ('!', _) => (TokenKind::Bang, false),
            ('<', _) => (TokenKind::Less, false),
            ('>', _) => (TokenKind::Greater, false),

            _ => {
                return Err(LexError::new(
                    format!("Unexpected character '{}'", ch),
                    self.start_line,
                    self.start_column,
                ));
            }
        };

        if consume_next {
            self.advance();
        }

        Ok(self.make_token(kind))
    }

    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }

            self.advance();
        }
    }

    fn skip_block_comment(&mut self) -> Result<(), LexError> {
        loop {
            if self.is_at_end() {
                return Err(LexError::new(
                    "Unterminated block comment".to_string(),
                    self.start_line,
                    self.start_column,
                ));
            }

            if self.peek() == Some('*') && self.peek_next() == Some('/') {
                self.advance(); // Consume *
                self.advance(); // Consume /
                return Ok(());
            }

            self.advance();
        }
    }

    fn scan_slash(&mut self) -> Result<Option<Token>, LexError> {
        match self.peek() {
            Some('/') => {
                self.advance();
                self.skip_line_comment();
                Ok(None)
            }

            Some('*') => {
                self.advance();
                self.skip_block_comment()?;
                Ok(None)
            }

            _ => Ok(Some(self.scan_operator('/')?)),
        }
    }

    fn is_digit(ch: char) -> bool {
        ch.is_ascii_digit()
    }

    fn scan_number(&mut self) -> Result<Token, LexError> {
        while let Some(ch) = self.peek() {
            if Self::is_digit(ch) {
                self.advance();
            } else {
                break;
            }
        }

        // Check whether this is a floating-point number.
        let is_float =
            self.peek() == Some('.') && self.peek_next().map(Self::is_digit).unwrap_or(false);

        if is_float {
            self.advance();

            while let Some(ch) = self.peek() {
                if Self::is_digit(ch) {
                    self.advance();
                } else {
                    break;
                }
            }

            if self.peek().is_some_and(Self::is_alpha) {
                while let Some(ch) = self.peek() {
                    if Self::is_alpha_numeric(ch) {
                        self.advance();
                    } else {
                        break;
                    }
                }

                return Err(LexError::new(
                    "Invalid character after numeric literal".to_string(),
                    self.start_line,
                    self.start_column,
                ));
            }
            let value = self.current_lexeme().parse::<f64>().map_err(|_| {
                LexError::new(
                    "Invalid float literal".to_string(),
                    self.start_line,
                    self.start_column,
                )
            })?;

            if !value.is_finite() {
                return Err(LexError::new(
                    "Float literal out of range".to_string(),
                    self.start_line,
                    self.start_column,
                ));
            }

            let mut token = self.make_token(TokenKind::FloatLiteral);
            token.literal = Some(super::token::Literal::Float(value));

            Ok(token)
        } else {
            if self.peek().is_some_and(Self::is_alpha) {
                while let Some(ch) = self.peek() {
                    if Self::is_alpha_numeric(ch) {
                        self.advance();
                    } else {
                        break;
                    }
                }

                return Err(LexError::new(
                    "Invalid character after numeric literal".to_string(),
                    self.start_line,
                    self.start_column,
                ));
            }

            let value = self.current_lexeme().parse::<i64>().map_err(|_| {
                LexError::new(
                    "Integer literal out of range".to_string(),
                    self.start_line,
                    self.start_column,
                )
            })?;

            let mut token = self.make_token(TokenKind::Integer);
            token.literal = Some(super::token::Literal::Integer(value));

            Ok(token)
        }
    }

    fn scan_string(&mut self, delimiter: char) -> Result<Token, LexError> {
        let mut value = String::new();

        while let Some(ch) = self.peek() {
            // Closing delimiter
            if ch == delimiter {
                self.advance();

                let mut token = self.make_token(TokenKind::StringLiteral);
                token.literal = Some(Literal::String(value));

                return Ok(token);
            }

            // Newlines are not allowed inside strings.
            if ch == '\n' {
                return Err(LexError::new(
                    format!("Unterminated string"),
                    self.start_line,
                    self.start_column,
                ));
            }

            // Escape sequences
            if ch == '\\' {
                let escape_line = self.line;
                let escape_column = self.column;

                self.advance();

                let escaped = self.advance().ok_or_else(|| {
                    LexError::new(
                        format!("Unterminated escape sequence"),
                        escape_line,
                        escape_column,
                    )
                })?;

                let escaped_char = match escaped {
                    'n' => '\n',
                    't' => '\t',
                    '\\' => '\\',
                    '"' => '"',
                    '\'' => '\'',

                    _ => {
                        self.recover_string(delimiter);

                        return Err(LexError::new(
                            format!("Invalid escape sequence '\\{}'", escaped),
                            escape_line,
                            escape_column,
                        ));
                    }
                };

                value.push(escaped_char);
            } else {
                value.push(ch);
                self.advance();
            }
        }

        Err(LexError::new(
            format!("Unterminated string"),
            self.start_line,
            self.start_column,
        ))
    }

    fn recover_string(&mut self, delimiter: char) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                return;
            }

            if ch == '\\' {
                self.advance();

                // Do not recover across a newline.
                if self.peek() == Some('\n') {
                    return;
                }

                if !self.is_at_end() {
                    self.advance();
                }

                continue;
            }

            if ch == delimiter {
                self.advance();
                return;
            }

            self.advance();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::token::Literal;

    #[test]
    fn test_integer_and_float_literals() {
        let mut scanner = Scanner::new("123 45.67");

        let result = scanner.scan_tokens();
        assert!(result.errors.is_empty());
        let tokens = result.tokens;

        assert_eq!(tokens[0].kind, TokenKind::Integer);
        assert_eq!(tokens[0].literal, Some(Literal::Integer(123)));

        assert_eq!(tokens[1].kind, TokenKind::FloatLiteral);
        assert_eq!(tokens[1].literal, Some(Literal::Float(45.67)));

        assert_eq!(tokens[2].kind, TokenKind::Eof);
    }

    #[test]
    fn test_boolean_literals() {
        let mut scanner = Scanner::new("true false");

        let result = scanner.scan_tokens();
        assert!(result.errors.is_empty());
        let tokens = result.tokens;

        assert_eq!(tokens[0].literal, Some(Literal::Boolean(true)));
        assert_eq!(tokens[0].kind, TokenKind::BooleanLiteral);

        assert_eq!(tokens[1].literal, Some(Literal::Boolean(false)));
        assert_eq!(tokens[1].kind, TokenKind::BooleanLiteral);
    }

    #[test]
    fn test_operators() {
        let mut scanner = Scanner::new("+ += ++ - -= --");

        let result = scanner.scan_tokens();
        assert!(result.errors.is_empty());
        let tokens = result.tokens;

        let expected = vec![
            TokenKind::Plus,
            TokenKind::PlusEqual,
            TokenKind::PlusPlus,
            TokenKind::Minus,
            TokenKind::MinusEqual,
            TokenKind::MinusMinus,
            TokenKind::Eof,
        ];

        let actual: Vec<TokenKind> = tokens.iter().map(|t| t.kind.clone()).collect();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_comments_are_ignored() {
        let mut scanner = Scanner::new("let x = 10; // comment\n/* block comment */ let y = 20;");

        let result = scanner.scan_tokens();
        assert!(result.errors.is_empty());
        let tokens = result.tokens;

        let expected = vec![
            TokenKind::Let,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::Integer,
            TokenKind::Semicolon,
            TokenKind::Let,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::Integer,
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        let actual: Vec<TokenKind> = tokens.iter().map(|t| t.kind.clone()).collect();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_unterminated_block_comment() {
        let mut scanner = Scanner::new("/* unfinished");

        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 1);
        assert!(
            result.errors[0]
                .message
                .contains("Unterminated block comment")
        );
    }

    #[test]
    fn test_unterminated_string() {
        let mut scanner = Scanner::new("\"unfinished");

        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("Unterminated string"));
    }
    #[test]
    fn test_string_escapes() {
        let source = r#""Hello\nWorld" 'It\'s NEXUS' "He said \"Hi\"" "C:\\NEXUS""#;

        let mut scanner = Scanner::new(source);

        let result = scanner.scan_tokens();
        assert!(result.errors.is_empty());
        let tokens = result.tokens;

        // Newline escape
        assert_eq!(tokens[0].lexeme, r#""Hello\nWorld""#);
        assert_eq!(
            tokens[0].literal,
            Some(Literal::String("Hello\nWorld".to_string()))
        );

        // Escaped single quote
        assert_eq!(
            tokens[1].literal,
            Some(Literal::String("It's NEXUS".to_string()))
        );

        // Escaped double quotes
        assert_eq!(
            tokens[2].literal,
            Some(Literal::String("He said \"Hi\"".to_string()))
        );

        // Escaped backslash
        assert_eq!(
            tokens[3].literal,
            Some(Literal::String("C:\\NEXUS".to_string()))
        );

        assert_eq!(tokens[4].kind, TokenKind::Eof);
    }

    #[test]
    fn test_invalid_escape_sequence() {
        let mut scanner = Scanner::new(r#""Hello\qWorld""#);

        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("Invalid escape sequence"));
    }

    #[test]
    fn test_invalid_escape_error_position() {
        let mut scanner = Scanner::new("\"Hello\\qWorld\"");

        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 1);

        assert_eq!(result.errors[0].line, 1);
        assert_eq!(result.errors[0].column, 7);
    }

    #[test]
    fn test_scanner_recovers_after_lexical_error() {
        let source = "let x = 10;\nlet y = @;\nlet z = 20;";

        let mut scanner = Scanner::new(source);
        let result = scanner.scan_tokens();

        // Exactly one lexical error
        assert_eq!(result.errors.len(), 1);

        // The scanner continues after encountering @
        assert_eq!(result.errors[0].line, 2);

        // The final declaration is still recognized
        assert!(result.tokens.iter().any(|token| { token.lexeme == "z" }));

        assert_eq!(result.tokens.last().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn test_division_operator() {
        let mut scanner = Scanner::new("10 / 2");

        let result = scanner.scan_tokens();

        assert!(result.errors.is_empty());

        assert_eq!(result.tokens[1].kind, TokenKind::Slash);
    }

    #[test]
    fn test_recovery_with_escaped_quote() {
        let source = r#""bad\q text with \"quoted\" text" let x = 10;"#;

        let mut scanner = Scanner::new(source);
        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 1);

        // The declaration after the invalid string must still be scanned.
        assert!(result.tokens.iter().any(|token| token.lexeme == "let"));
        assert!(result.tokens.iter().any(|token| token.lexeme == "x"));
        assert!(result.tokens.iter().any(|token| token.lexeme == "10"));
    }

    #[test]
    fn test_multiple_lexical_errors() {
        let source = "let x = @;\nlet y = #;\nlet z = 30;";

        let mut scanner = Scanner::new(source);
        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 2);

        assert_eq!(result.errors[0].line, 1);
        assert_eq!(result.errors[1].line, 2);

        // Scanner should continue after both errors.
        assert!(result.tokens.iter().any(|token| token.lexeme == "z"));
        assert!(result.tokens.iter().any(|token| token.lexeme == "30"));

        assert_eq!(result.tokens.last().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn test_invalid_number_identifier_combination() {
        let mut scanner = Scanner::new("let x = 123abc; let y = 20;");

        let result = scanner.scan_tokens();

        assert_eq!(result.errors.len(), 1);

        assert!(
            result.errors[0]
                .message
                .contains("Invalid character after numeric literal")
        );

        assert!(result.tokens.iter().any(|token| token.lexeme == "y"));
        assert!(result.tokens.iter().any(|token| token.lexeme == "20"));
    }
}
