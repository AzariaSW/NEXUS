# NEXUS Compiler Architecture

## 1. Introduction

NEXUS is designed as a multi-stage compiler implemented in Rust.

The compiler will transform source code into executable instructions through a sequence of analysis, transformation, and execution stages.

This document describes the intended architecture, explains the currently implemented lexical analyzer, and establishes the design direction for the remaining compiler components.

## 2. Compiler Pipeline

The planned NEXUS compiler pipeline consists of seven stages.

```mermaid
flowchart TD
    A["NEXUS Source Code"] --> B["Lexical Analysis"]
    B --> C["Syntax Analysis"]
    C --> D["Semantic Analysis"]
    D --> E["Intermediate Code Generation"]
    E --> F["Code Optimization"]
    F --> G["Bytecode Generation"]
    G --> H["Virtual Machine"]
    H --> I["Program Output"]
```

### 2.1 Lexical Analysis

**Status: Implemented**

The lexical analyzer reads source code and converts it into a sequence of tokens.

Responsibilities:

- Recognize identifiers and keywords.
- Recognize literals.
- Recognize operators and punctuation.
- Ignore whitespace and comments.
- Detect lexical errors.
- Report error positions.
- Recover from supported lexical errors.

Main implementation files:

```text
lexer/
├── mod.rs
├── token.rs
├── scanner.rs
└── error.rs
```

The output is a collection of tokens and lexical errors.

### 2.2 Syntax Analysis

**Status: Planned**

The parser will receive tokens from the lexer and verify that they follow the NEXUS grammar.

It will construct an Abstract Syntax Tree (AST), representing the structure of the program.

### 2.3 Semantic Analysis

**Status: Planned**

Semantic analysis will check whether a syntactically valid program follows the language's semantic rules.

Planned responsibilities include:

- Variable declaration checks.
- Identifier resolution.
- Scope management.
- Type checking.
- Expression compatibility.
- Validation of language-specific semantic constraints.

### 2.4 Intermediate Code Generation

**Status: Planned**

The compiler will translate the AST into an intermediate representation using Three-Address Code (TAC).

TAC will provide a simpler representation of operations and expressions, making subsequent optimization and code generation easier.

### 2.5 Code Optimization

**Status: Planned**

The optimization stage will improve the generated intermediate code while preserving program behavior.

The specific optimization algorithms have not yet been selected.

### 2.6 Bytecode Generation

**Status: Planned**

Optimized intermediate code will be translated into instructions for the NEXUS virtual machine.

The bytecode format and instruction set will be specified during this stage.

### 2.7 Virtual Machine

**Status: Planned**

The virtual machine will execute generated NEXUS bytecode.

Its architecture, memory model, instruction execution mechanism, and runtime behavior remain to be designed.

## 3. Current Lexer Architecture

The implemented lexer consists of three main components.

### 3.1 Token System

The token system is defined in `token.rs`.

It contains:

- `TokenKind`: Defines token categories.
- `Literal`: Stores interpreted literal values.
- `Token`: Represents an individual token.

Each token stores its kind, lexeme, optional literal, and source position.

### 3.2 Scanner

The scanner is implemented in `scanner.rs`.

It maintains:

- Source characters.
- Token starting index.
- Current scanning index.
- Current line and column.
- Token starting line and column.

The scanner uses helper methods to recognize different lexical elements.

### 3.3 Lexical Error System

The error system is implemented in `error.rs`.

`LexError` contains:

- `message`
- `line`
- `column`

The scanner uses Rust's `Result` type to propagate errors between helper functions.

The main scanning operation collects errors and continues scanning when recovery is possible.

## 4. Lexer Data Flow

The current lexical analysis process can be represented as follows:

```mermaid
flowchart TD
    A["Source File (.nxs)"] --> B["Scanner::new()"]
    B --> C["Read Next Character"]
    C --> D{"Character Type?"}
    D --> E["Recognize Token"]
    D --> F["Skip Whitespace / Comments"]
    D --> G["Detect Lexical Error"]
    E --> H["Append Token"]
    F --> C
    G --> I["Recover and Store Error"]
    I --> C
    H --> C
    C --> J["End of Source"]
    J --> K["Append EOF"]
    K --> L["ScanResult"]
    L --> M["Tokens"]
    L --> N["Lexical Errors"]
```

The scanner returns a `ScanResult` containing:

```rust
pub struct ScanResult {
    pub tokens: Vec<Token>,
    pub errors: Vec<LexError>,
}
```

## 5. Abstract Syntax Tree

**Status: Planned**

The AST will represent the logical structure of a NEXUS program independently of its original source formatting.

The AST node types will be designed after the language grammar is established.

The planned AST will need to represent:

- Expressions.
- Literals.
- Variable references.
- Variable declarations.
- Assignments.
- Binary and unary operations.
- Conditional statements.
- Loops.
- Output statements.

## 6. Symbol Table

**Status: Planned**

The symbol table will store information about identifiers declared in a program.

Its design will be based on the language's scoping and type rules.

Potential information stored for each symbol includes:

- Identifier name.
- Data type.
- Scope information.
- Declaration information.

The exact data structure and scope management strategy will be determined during semantic analysis design.

## 7. Semantic Analysis

**Status: Planned**

The semantic analyzer will use the AST and symbol table to validate program meaning.

It will be responsible for detecting issues that cannot be identified by lexical or syntactic analysis alone.

Examples include:

- Use of undeclared variables.
- Duplicate declarations where prohibited.
- Incompatible types.
- Invalid operations between values.

The precise rules will be defined in the language specification.

## 8. Three-Address Code

**Status: Planned**

Three-Address Code (TAC) will serve as the compiler's intermediate representation.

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

The algorithms and their implementation details will be established later.

## 10. Bytecode Instruction Set

**Status: Planned**

The bytecode instruction set will define the operations supported by the NEXUS virtual machine.

Its design will account for:

- Arithmetic operations.
- Comparison operations.
- Logical operations.
- Variable access.
- Control flow.
- Function calls, if supported by the language.
- Input and output.

The exact instruction formats and operand representations have not yet been defined.

## 11. Virtual Machine Architecture

**Status: Planned**

The NEXUS virtual machine will execute the bytecode generated by the compiler.

Its design will establish:

- Instruction fetching and decoding.
- Instruction execution.
- Runtime memory management.
- Operand and value storage.
- Control-flow handling.
- Runtime error handling.

The execution model, including whether it uses a stack-based or register-based architecture, remains undecided.

## 12. Worked Compiler Example

Consider the following NEXUS source:

```text
let age = 20;
```

### Stage 1: Lexical Analysis

The lexer recognizes the following sequence:

```text
Let("let")
Identifier("age")
Assign("=")
Integer("20")
Semicolon(";")
Eof
```

The actual tokens also contain source positions and literal values where applicable.

### Stage 2: Syntax Analysis

The parser will eventually determine whether the token sequence follows the declaration grammar and construct an AST node.

### Stage 3: Semantic Analysis

The semantic analyzer will eventually validate the declaration, identifier, and associated type rules.

### Later Stages

Intermediate code generation, optimization, bytecode generation, and virtual machine execution will be defined as those components are implemented.

Only Stage 1 currently exists in the working compiler.

## 13. Architecture Design Principles

The NEXUS compiler will follow these principles:

1. **Modularity:** Each compiler stage should have a clearly defined responsibility.
2. **Separation of concerns:** Lexical, syntactic, semantic, and runtime operations should remain separate.
3. **Error reporting:** Compiler errors should provide useful information about their source locations.
4. **Maintainability:** Components should be understandable and independently testable.
5. **Incremental development:** Each stage should be implemented and tested before integration with the next.

---

**End of NEXUS Compiler Architecture**