use crate::lexer::token::Literal;

// ============================================================
// NODE IDENTIFICATION
// ============================================================

/// Unique identifier assigned to each AST node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u32);

// ============================================================
// SOURCE LOCATION
// ============================================================

/// Represents a position in the source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// Represents the source range occupied by an AST node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

impl Span {
    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }
}

// ============================================================
// TYPES
// ============================================================

/// Types supported by the NEXUS language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
}

// ============================================================
// OPERATORS
// ============================================================

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Negate, // -
    Not,    // !
}

/// Increment/decrement operators used in expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncrementOp {
    Increment,
    Decrement,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    // Arithmetic
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,

    // Comparison
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,

    // Logical
    And,
    Or,
}

// ============================================================
// EXPRESSIONS
// ============================================================

/// An expression in the NEXUS language.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub id: NodeId,
    pub span: Span,
    pub kind: ExprKind,
}

/// Different kinds of expressions.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Literal values: integers, floats, booleans and strings.
    Literal(Literal),

    /// Reference to a variable.
    Identifier(String),

    /// Unary expression: -x, !x.
    Unary {
        operator: UnaryOp,
        operand: Box<Expr>,
    },

    /// Prefix or postfix integer increment/decrement expression.
    Increment {
        name: String,
        operator: IncrementOp,
        is_prefix: bool,
    },

    /// Binary expression: x + y, x * y, etc.
    Binary {
        left: Box<Expr>,
        operator: BinaryOp,
        right: Box<Expr>,
    },

    /// Parenthesized expression: (x + y).
    Grouping(Box<Expr>),
}

// ============================================================
// STATEMENTS
// ============================================================

/// A statement in the NEXUS language.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub id: NodeId,
    pub span: Span,
    pub kind: StmtKind,
}

/// Different kinds of statements.
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// Variable declaration:
    /// let age: int = 20;
    VariableDeclaration {
        name: String,
        var_type: Type,
        initializer: Expr,
    },

    /// Variable assignment:
    /// age = 25;
    Assignment { name: String, value: Expr },

    /// Print statement:
    /// print(age);
    Print { expression: Expr },

    /// Conditional statement:
    /// if (condition) { ... } else { ... }
    If {
        condition: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },

    /// While loop:
    /// while (condition) { ... }
    While { condition: Expr, body: Box<Stmt> },

    /// Block of statements:
    /// { ... }
    Block { statements: Vec<Stmt> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
