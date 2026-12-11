# NEXUS Compiler Architecture

## 1. Introduction

NEXUS is a multi-stage compiler project implemented in Rust. Its intended goal is to transform NEXUS source programs into executable instructions for a custom virtual machine.

The compiler is being developed incrementally. The lexical analyzer and syntax analyzer are implemented and tested. Semantic analysis, intermediate representation, optimization, bytecode generation, and the virtual machine remain future stages.

This document distinguishes implemented components from planned architecture.

## 2. Compiler Pipeline

The intended compiler pipeline is:

```mermaid
flowchart TD
    A["NEXUS Source Code"] --> B["Lexical Analysis"]
    B --> C["Syntax Analysis"]
    C --> D["Semantic Analysis"]
    D --> E["Intermediate Representation (TAC)"]
    E --> F["Code Optimization"]
    F --> G["Bytecode Generation"]
    G --> H["NEXUS Virtual Machine"]
    H --> I["Program Output"]
```

### 2.1 Lexical Analysis

**Status: Implemented**

The lexical analyzer reads source code and converts it into tokens.

Responsibilities:

- Recognize identifiers and keywords.
- Recognize integer, floating-point, Boolean, and string literals.
- Recognize operators and punctuation.
- Ignore whitespace and comments.
- Detect lexical errors and report their positions.
- Collect multiple errors and recover where possible.

Main implementation files:

```text
src/
└── lexer/
    ├── mod.rs
    ├── token.rs
    ├── scanner.rs
    └── error.rs
```

The scanner returns a `ScanResult` containing the token sequence and collected lexical errors.

### 2.2 Syntax Analysis

**Status: Implemented**

The parser receives tokens from the lexer, checks their grammatical structure, and constructs an Abstract Syntax Tree (AST).

The implementation is a handwritten recursive-descent parser using one-token lookahead. It does not perform semantic checks.

Main implementation files:

```text
src/
└── parser/
    ├── mod.rs
    ├── ast.rs
    ├── error.rs
    └── parser.rs
```

Current parser capabilities:

- Typed variable declarations.
- Variable assignments.
- Print statements.
- Blocks and nested blocks.
- `if` statements with optional `else` blocks.
- `while` loops.
- Literal and identifier expressions.
- Grouping and unary expressions.
- Binary arithmetic, comparison, equality, and logical expressions.
- Operator precedence and associativity.
- Syntax-error collection and statement-level recovery.

The parser returns a `Program` AST. Parse errors are available separately from the parser.

### 2.3 Semantic Analysis

**Status: Planned**

Semantic analysis will validate whether a syntactically valid program follows NEXUS language rules.

Planned responsibilities include:

- Variable declaration checks.
- Identifier resolution.
- Scope management.
- Duplicate declaration detection.
- Type checking.
- Expression and operator type compatibility.
- Validation of semantic constraints.

The parser intentionally accepts some programs that may later fail semantic analysis. For example, it can construct an AST for a declaration whose initializer has a different type from the declared variable type, or for a reference to an undeclared identifier.

### 2.4 Intermediate Representation

**Status: Planned**

The compiler is intended to translate the validated AST into an intermediate representation using Three-Address Code (TAC).

TAC will provide a simpler representation of operations and expressions, making subsequent optimization and code generation easier.

### 2.5 Code Optimization

**Status: Planned**

The optimization stage will improve the intermediate representation while preserving program behavior.

Potential techniques to evaluate include:

- Constant folding.
- Constant propagation.
- Dead code elimination.
- Common subexpression elimination.
- Algebraic simplification.

The specific algorithms and their implementation details have not yet been selected.

### 2.6 Bytecode Generation

**Status: Planned**

The compiler will translate the intermediate representation into instructions for the NEXUS virtual machine.

The bytecode format, instruction set, and operand representation will be specified during implementation.

### 2.7 Virtual Machine

**Status: Planned**

The virtual machine will execute generated NEXUS bytecode.

The project direction is to use a custom stack-based virtual machine with variables stored in numbered slots. The detailed memory model, instruction execution mechanism, and runtime behavior still need to be designed and implemented.

## 3. Lexer Architecture

The implemented lexer consists of three main components.

### 3.1 Token System

The token system is defined in `src/lexer/token.rs`.

It contains:

- `TokenKind`: token categories.
- `Literal`: interpreted literal values.
- `Token`: an individual token.

Each token stores its kind, original lexeme, optional literal value, and source line and column.

### 3.2 Scanner

The scanner is implemented in `src/lexer/scanner.rs`.

It maintains the source characters, token start and current indices, current line and column, and token-start line and column.

The scanner uses helper methods to recognize lexical elements and produce tokens.

### 3.3 Lexical Error System

The error system is implemented in `src/lexer/error.rs`.

`LexError` contains:

- `message`
- `line`
- `column`

The scanner collects errors and continues scanning when recovery is possible. Its result contains both tokens and lexical errors.

## 4. Parser Architecture

### 4.1 Parsing Strategy

The parser is a handwritten recursive-descent parser with one-token lookahead. Each grammar production is implemented by a corresponding parsing method or expression-precedence level.

The parser receives the lexer's token vector. It ensures that an EOF token is present, then advances through the token sequence while constructing AST nodes.

### 4.2 Statement Parsing

The parser currently recognizes these statement forms:

- Variable declaration: `let name: type = expression;`
- Assignment: `name = expression;`
- Print: `print(expression);`
- Block: `{ statements }`
- Conditional: `if (expression) { statements }` with an optional `else` block.
- Loop: `while (expression) { statements }`

The parser reuses expression parsing for declaration initializers, assignments, print arguments, and control-flow conditions.

### 4.3 Expression Parsing

Expressions are parsed through precedence levels. From highest to lowest, the current precedence is:

1. Unary: `!`, `-` (right-associative).
2. Multiplicative: `*`, `/`, `%` (left-associative).
3. Additive: `+`, `-` (left-associative).
4. Comparison: `<`, `>`, `<=`, `>=` (left-associative).
5. Equality: `==`, `!=` (left-associative).
6. Logical AND: `&&` (left-associative).
7. Logical OR: `||` (left-associative).

Primary expressions include literals, identifiers, and parenthesized expressions.

### 4.4 Abstract Syntax Tree

The AST is defined in `src/parser/ast.rs`. It represents program structure independently of source formatting.

The principal structures are:

- `Program`: top-level statements.
- `Stmt` / `StmtKind`: statement nodes.
- `Expr` / `ExprKind`: expression nodes.
- `Type`: `Int`, `Float`, `Bool`, and `String`.
- `UnaryOp` and `BinaryOp`: operators.
- `NodeId`: an identifier assigned to each AST node.
- `Position` and `Span`: source-location information.

Statement variants include variable declarations, assignments, print statements, conditionals, loops, and blocks. Expression variants include literals, identifiers, unary expressions, binary expressions, and grouping.

Each statement and expression carries a `NodeId` and source span. The current span convention uses an inclusive start and exclusive end position. Node IDs are assigned during AST construction and are not guaranteed to remain stable across edits or separate parses.

### 4.5 Parse Error Handling and Recovery

`ParseError`, defined in `src/parser/error.rs`, stores:

- Error message.
- Line and column.
- Expected token kinds.
- Found token kind.
- Found lexeme.

The parser collects multiple syntax errors. Its statement-level synchronization attempts to resume at useful boundaries such as semicolons, statement-start tokens, and closing braces. A closing brace is preserved for the enclosing block parser.

Successfully parsed statements can remain in the AST even when other statements are malformed. The malformed statement itself may be omitted.

The parser does not perform name resolution or type checking. Those are semantic-analysis responsibilities.

## 5. Front-End Data Flow

The implemented front end can be represented as follows:

```mermaid
flowchart TD
    A["NEXUS Source Text"] --> B["Scanner::new()"]
    B --> C["Scanner::scan_tokens()"]
    C --> D["ScanResult"]
    D --> E["Token Vector"]
    D --> F["Lexical Errors"]
    E --> G["Parser::new()"]
    G --> H["Parser::parse_program()"]
    H --> I["Program AST"]
    H --> J["Parse Errors"]
    I --> K["Future Semantic Analysis"]
```

The lexer and parser collect their errors separately. A later compiler-driver layer can coordinate these stages and decide whether to continue after lexical errors.

## 6. Symbol Table

**Status: Planned**

The symbol table will store information about identifiers declared in a program.

Its design will be established during semantic-analysis development and must support the language's scope rules.

Potential information stored for each symbol includes:

- Identifier name.
- Declared data type.
- Scope information.
- Declaration source location.
- Any additional metadata needed by later stages.

The exact data structure and scope-management strategy have not yet been implemented.

## 7. Semantic Analysis

**Status: Planned**

The semantic analyzer will traverse the AST and use symbol information to validate program meaning.

Expected checks include:

- Use of undeclared variables.
- Duplicate declarations where prohibited.
- Assignment to compatible variable types.
- Initializer type compatibility.
- Valid operand types for unary and binary operators.
- Boolean conditions for `if` and `while`, if required by the final language rules.

These are planned checks. Their detailed rules will be formalized as semantic analysis is designed.

## 8. Three-Address Code

**Status: Planned**

Three-Address Code (TAC) is the intended intermediate representation.

A typical TAC instruction has at most three addresses: two operands and a destination.

For example, the expression:

```text
a = b + c * d
```

could be represented as:

```text
t1 = c * d
t2 = b + t1
a = t2
```

This is an illustrative example of the intended representation, not an implemented NEXUS output.

## 9. Code Optimization

**Status: Planned**

The optimization stage will operate on the intermediate representation.

Potential techniques to evaluate include:

- Constant folding.
- Constant propagation.
- Dead code elimination.
- Common subexpression elimination.
- Algebraic simplification.

No optimization pass has been implemented yet.

## 10. Bytecode Instruction Set

**Status: Planned**

The bytecode instruction set will define the operations supported by the NEXUS virtual machine.

Its design will account for:

- Arithmetic operations.
- Comparison operations.
- Logical operations.
- Variable access.
- Control flow.
- Input and output.
- Additional constructs if the language is extended.

The exact instruction formats and operand representations have not yet been defined.

## 11. Virtual Machine Architecture

**Status: Planned**

The NEXUS virtual machine is intended to be stack-based, with variables stored in numbered slots.

Its design will establish:

- Instruction fetching and decoding.
- Instruction execution.
- Operand-stack behavior.
- Variable-slot storage and access.
- Control-flow handling.
- Runtime error handling.

The detailed execution model and runtime data structures remain to be implemented.

## 12. Worked Front-End Example

Consider this NEXUS source:

```nexus
let age: int = 20;
print(age + 2 * 3);
```

### Stage 1: Lexical Analysis

The lexer recognizes a token sequence corresponding to:

```text
Let("let")
Identifier("age")
Colon(":")
Int("int")
Assign("=")
Integer("20")
Semicolon(";")
Print("print")
LeftParen("(")
Identifier("age")
Plus("+")
Integer("2")
Star("*")
Integer("3")
RightParen(")")
Semicolon(";")
Eof
```

Tokens also contain source positions and interpreted literal values where applicable.

### Stage 2: Syntax Analysis

The parser constructs a `Program` containing two statements:

1. A `VariableDeclaration` for `age`, with declared type `Int` and integer initializer `20`.
2. A `Print` statement whose expression is a binary addition. The right-hand side of that addition is a multiplication expression, reflecting the higher precedence of `*` over `+`.

The AST represents structure; it does not evaluate the expression.

### Later Stages

Semantic analysis will validate the declaration and identifier use. TAC generation, optimization, bytecode generation, and virtual-machine execution will be implemented in later stages.

## 13. Testing Strategy

The lexer and parser are tested independently using Rust unit tests.

The parser tests cover:

- Valid declarations and statements.
- All currently supported statement forms.
- Nested blocks and control-flow constructs.
- Expression parsing, precedence, and associativity.
- AST structure and literal preservation.
- Invalid syntax and expected-token reporting.
- Error recovery and preservation of later valid statements.
- Syntax that is lexically recognized but not yet supported by the parser.

The current project test run reported 81 passing tests in total across the lexer and parser test suites. This is a project test result, not a claim that every possible input has been tested.

## 14. Architecture Design Principles

The NEXUS compiler follows these design principles:

1. **Modularity:** Each compiler stage has a clearly defined responsibility.
2. **Separation of concerns:** Lexical, syntactic, semantic, and runtime operations remain separate.
3. **Error reporting:** Errors provide useful source-location and diagnostic information.
4. **Maintainability:** Components should be understandable and independently testable.
5. **Incremental development:** Each stage is implemented and tested before integration with the next.
6. **Structured representations:** The AST and later intermediate representations separate program meaning from source formatting.

---

**End of NEXUS Compiler Architecture**
