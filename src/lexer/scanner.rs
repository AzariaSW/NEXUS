use super::token::{Token, TokenKind};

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

            "true" => TokenKind::True,
            "false" => TokenKind::False,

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
        let kind = Self::keyword_kind(&text);

        self.make_token(kind)
    }

    fn scan_token(&mut self) -> Result<Option<Token>, String> {
        let ch = self.advance().unwrap();

        match ch {
            ' ' | '\r' | '\t' | '\n' => Ok(None),

            ch if Self::is_alpha(ch) => Ok(Some(self.scan_identifier())),

            _ => Err(format!(
                "Unexpected character '{}' at line {}, column {}",
                ch, self.start_line, self.start_column
            )),
        }
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while !self.is_at_end() {
            self.start = self.current;
            self.start_line = self.line;
            self.start_column = self.column;

            if let Some(token) = self.scan_token()? {
                tokens.push(token);
            }
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            lexeme: String::new(),
            literal: None,
            line: self.line,
            column: self.column,
        });

        Ok(tokens)
    }
}
