# NEXUS Compiler Architecture

## 1. Introduction

NEXUS is a multi-stage compiler project implemented in Rust. Its long-term goal is to transform NEXUS source programs into executable instructions for a custom virtual machine.

The compiler is being developed incrementally. Its current implementation includes:

- Lexical analysis.
- Syntax analysis.
- Abstract Syntax Tree (AST) construction.
- Semantic analysis.
- Symbol table and scope management.
- Compiler report generation.

The following stages are planned:

- Three-Address Code (TAC) generation.
- Code optimization.
- Bytecode generation.
- Virtual machine implementation and execution.

This document describes the architecture as it currently exists. Planned components are clearly distinguished from implemented ones.

---

## 2. Compiler Pipeline

The intended complete compiler pipeline is:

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

Lexical analysis, syntax analysis, semantic analysis, TAC generation, IR validation, and IR optimization are implemented. Bytecode generation and virtual-machine execution are planned.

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

The scanner returns a `ScanResult` containing:

- `tokens`: The sequence of recognized tokens.
- `errors`: The lexical errors collected during scanning.

The scanner attempts to continue after an error when recovery is possible.

### 2.2 Syntax Analysis

**Status: Implemented**

The parser receives tokens from the lexer, checks their grammatical structure, and constructs an Abstract Syntax Tree (AST).

The implementation is a handwritten recursive-descent parser using one-token lookahead.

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

The parser does not perform name resolution or type checking.

### 2.3 Semantic Analysis

**Status: Implemented**

Semantic analysis validates whether a syntactically valid program follows the rules of the NEXUS language.

Responsibilities:

- Variable declaration checks.
- Identifier resolution.
- Scope management.
- Duplicate declaration detection.
- Type checking.
- Expression and operator type compatibility.
- Assignment validation.
- Boolean condition validation.
- Semantic error collection.
- Recording semantic analysis events.

Main implementation files:

```text
src/
└── semantic/
    ├── mod.rs
    ├── types.rs
    ├── scope.rs
    ├── symbol_table.rs
    ├── error.rs
    ├── events.rs
    └── analyzer.rs
```

The analyzer traverses the AST and produces a `SemanticResult` containing semantic information and collected errors.

The parser intentionally accepts some programs that may later fail semantic analysis. For example, it can construct an AST for a declaration whose initializer has a different type from the declared variable type, or for a reference to an undeclared identifier.

The semantic analyzer is responsible for detecting these problems.

### 2.4 Intermediate Representation

**Status: Implemented**

The compiler translates the semantically validated AST into an intermediate representation using Three-Address Code (TAC).

The IR uses structured instructions rather than formatted text. Its instruction kinds include:

- `Move`: Copies an operand into a variable or temporary destination.
- `Unary`: Applies a unary operation.
- `Binary`: Applies a binary operation.
- `Print`: Represents output of an operand.
- `Label`: Marks a control-flow destination.
- `Jump`: Performs an unconditional jump.
- `JumpIfFalse`: Performs a conditional jump when its condition is false.

Operands represent constants, variables identified by `SymbolId`, or temporaries identified by `TempId`. Control-flow destinations use `LabelId`. The IR program also stores semantic types for generated temporaries.

The generator supports declarations, assignments, print statements, conditionals, loops, blocks, literals, identifiers, unary expressions, binary expressions, and grouping expressions. It uses semantic analysis results to resolve variables to symbol IDs.

IR generation collects errors. Statement-level recovery prevents a failed statement from leaving partially generated instructions or temporary metadata behind.

### 2.5 IR Validation

**Status: Implemented**

Generated IR is validated before optimization, and optimized IR is validated again afterward.

The validator checks:

- Duplicate labels and unresolved jump targets.
- Temporary use-before-definition.
- Duplicate temporary definitions.
- Missing type metadata for defined temporaries.
- Variable references that do not correspond to symbols in the semantic result.

Validation errors retain the relevant instruction index and source information. The validator uses the semantic result to verify variable references.

### 2.6 Code Optimization

**Status: Implemented**

The optimizer operates directly on structured IR instructions and repeats its passes until an iteration produces no further changes.

The implemented passes are:

- **Constant folding:** Evaluates supported unary and binary operations when their operands are constants. Operations that would overflow, divide by zero, or produce a non-finite floating-point result are left unfurled.
- **Constant propagation:** Replaces known temporary values with constants within straight-line instruction regions. Propagation is conservatively cleared at labels and jump instructions so values are not assumed across control-flow boundaries.
- **Dead code elimination:** Removes unused temporary-producing instructions. It preserves output, variable assignments, labels, and jumps.

The optimizer records the number of changes made by each pass. IR validation is performed both before and after optimization.

The current constant propagation pass tracks temporary values, not values stored in variable slots. Therefore, constants assigned to variables are not necessarily propagated into later expressions. This is a current optimization limitation, not an IR validation failure.

### 2.7 Bytecode Generation

**Status: Planned**

The compiler will translate the validated and optimized intermediate representation into instructions for the NEXUS virtual machine.

The bytecode format, instruction set, and operand representation will be specified during implementation.

### 2.8 Virtual Machine

**Status: Planned**

The virtual machine will execute generated NEXUS bytecode.

The project direction is to use a custom stack-based virtual machine with variables stored in numbered slots.

The detailed memory model, instruction execution mechanism, and runtime behavior still need to be designed and implemented.

---

## 3. Lexer Architecture

The implemented lexer consists of three main components.

### 3.1 Token System

The token system is defined in `src/lexer/token.rs`.

It contains:

- `TokenKind`: Token categories.
- `Literal`: Interpreted literal values.
- `Token`: An individual token.

Each token stores its kind, original lexeme, optional literal value, and source line and column.

### 3.2 Scanner

The scanner is implemented in `src/lexer/scanner.rs`.

It maintains:

- Source characters.
- Token start and current indices.
- Current line and column.
- Token-start line and column.

The scanner uses helper methods to recognize lexical elements and produce tokens.

Its scanning result contains both recognized tokens and collected lexical errors.

### 3.3 Lexical Error System

The error system is implemented in `src/lexer/error.rs`.

`LexError` contains:

- `message`
- `line`
- `column`

The scanner collects errors and continues scanning when recovery is possible.

This allows multiple lexical problems to be reported during one scanning operation rather than stopping at the first error.

---

## 4. Parser Architecture

### 4.1 Parsing Strategy

The parser is a handwritten recursive-descent parser with one-token lookahead.

Each grammar production is implemented by a corresponding parsing method or expression-precedence level.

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

The parser uses a shared binary-expression parsing approach for precedence levels, constructing nested expression nodes according to operator precedence and associativity.

### 4.4 Abstract Syntax Tree

The AST is defined in `src/parser/ast.rs`. It represents program structure independently of source formatting.

The principal structures are:

- `Program`: Top-level statements.
- `Stmt` / `StmtKind`: Statement nodes.
- `Expr` / `ExprKind`: Expression nodes.
- `Type`: `Int`, `Float`, `Bool`, and `String`.
- `UnaryOp` and `BinaryOp`: Operators.
- `NodeId`: An identifier assigned to each AST node.
- `Position` and `Span`: Source-location information.

Statement variants include variable declarations, assignments, print statements, conditionals, loops, and blocks.

Expression variants include literals, identifiers, unary expressions, binary expressions, and grouping.

Each statement and expression carries a `NodeId` and source span. The current span convention uses an inclusive start and exclusive end position.

Node IDs are assigned during AST construction and are not guaranteed to remain stable across edits or separate parses.

### 4.5 Parse Error Handling and Recovery

`ParseError`, defined in `src/parser/error.rs`, stores:

- Error message.
- Line and column.
- Expected token kinds.
- Found token kind.
- Found lexeme.

The parser collects multiple syntax errors.

Its statement-level synchronization attempts to resume at useful boundaries such as semicolons, statement-start tokens, and closing braces. A closing brace is preserved for the enclosing block parser.

Successfully parsed statements can remain in the AST even when other statements are malformed. The malformed statement itself may be omitted.

The parser does not perform name resolution or type checking. Those are semantic-analysis responsibilities.

---

## 5. Symbol Table and Scope Architecture

**Status: Implemented**

The symbol table is implemented in:

- `src/semantic/scope.rs`
- `src/semantic/symbol_table.rs`

It stores information about declared variables and maintains the scope relationships required for variable resolution.

### 5.1 Symbol Representation

Each symbol is represented by a `Symbol` containing:

- `id`: Unique symbol identifier.
- `name`: Variable name.
- `ty`: Declared semantic type.
- `scope_id`: Scope in which the variable was declared.
- `declared_at`: Source span of the declaration.

`SymbolId` identifies a symbol independently of its name.

### 5.2 Scope Representation

Each scope is represented by a `Scope` containing:

- `id`: Unique scope identifier.
- `parent`: Optional parent scope ID.
- `children`: Child scope IDs.
- `symbols`: Mapping of names to symbol IDs.

`ScopeId` identifies a scope.

The symbol table stores scopes and symbols in indexed collections and maintains a current scope.

### 5.3 Scope Management

The symbol table supports:

- Creating a global scope.
- Entering a nested scope.
- Exiting the current scope.
- Declaring symbols.
- Resolving symbols.
- Retrieving symbols and scopes by ID.

Each nested block introduces a new scope.

The language allows shadowing: a variable in an inner scope may use the same name as a variable in an outer scope.

However, duplicate declarations within the same scope are rejected.

### 5.4 Variable Resolution

When resolving an identifier, the symbol table searches the current scope first.

If the name is not found, it searches the parent scope. This continues outward until a matching declaration is found or the global scope is reached.

The symbol table retains records for scopes that have been exited, but resolution follows the active scope's parent chain. Consequently, variables declared in an exited inner scope are not visible outside that scope.

This structure supports nested blocks and lexical scope rules.

---

## 6. Semantic Analysis Architecture

**Status: Implemented**

The semantic analyzer is implemented in `src/semantic/analyzer.rs`.

It traverses the AST and uses the symbol table to validate program meaning.

### 6.1 Semantic Type System

The semantic type system is defined in `src/semantic/types.rs`.

It represents the four NEXUS types:

```rust
pub enum SemanticType {
    Int,
    Float,
    Bool,
    String,
}
```

The type system provides operations for:

- Converting declared AST types into semantic types.
- Determining the type of literal values.
- Checking whether a type is numeric.
- Determining valid unary operation result types.
- Determining valid binary operation result types.

The type system enforces strict compatibility. It does not implicitly convert between `int` and `float`.

The detailed operator compatibility rules are documented in the NEXUS Language Reference.

### 6.2 Analyzer Responsibilities

The analyzer processes the following AST constructs:

| AST construct        | Semantic responsibility                                 |
| -------------------- | ------------------------------------------------------- |
| Variable declaration | Analyze initializer, check type, declare symbol         |
| Assignment           | Analyze assigned expression, resolve target, check type |
| Print                | Analyze the printed expression                          |
| If                   | Analyze condition and both branches                     |
| While                | Analyze condition and loop body                         |
| Block                | Enter scope, analyze statements, exit scope             |
| Literal              | Determine literal type                                  |
| Identifier           | Resolve variable and retrieve its type                  |
| Grouping             | Analyze contained expression                            |
| Unary expression     | Check operand type and operator compatibility           |
| Binary expression    | Analyze operands and check operator compatibility       |

### 6.3 Declaration Analysis

For a variable declaration, the analyzer:

1. Analyzes the initializer expression.
2. Determines its semantic type.
3. Compares the initializer type with the declared type.
4. Reports a type mismatch if they differ.
5. Attempts to register the declared variable in the current scope.

The initializer is analyzed before the new variable is registered. This allows an outer variable with the same name to be resolved in the initializer.

If the initializer has an invalid type, the variable is still registered using its declared type. This avoids generating unnecessary undeclared-variable errors for later references to that declaration.

A duplicate declaration is rejected by the symbol table.

### 6.4 Assignment Analysis

For an assignment, the analyzer:

1. Analyzes the right-hand expression.
2. Resolves the assignment target.
3. Checks whether the target exists.
4. Compares the expression type with the target variable's declared type.
5. Reports an error if the target is undeclared or the types are incompatible.

The resolved assignment target is recorded using the assignment statement's `NodeId`, because the AST represents its target as a name rather than as a separate identifier expression node.

### 6.5 Expression Analysis

The analyzer determines expression types recursively.

For binary expressions, both operands are analyzed independently. This allows the analyzer to report multiple independent errors within the same expression rather than stopping after the first invalid operand.

For valid expressions, the inferred type is recorded using the expression's `NodeId`.

### 6.6 Condition Validation

The analyzer checks that `if` and `while` conditions have type `bool`.

A condition with type `int`, `float`, or `string` produces a semantic error.

### 6.7 Scope Analysis

When the analyzer encounters a block, it:

1. Enters a new scope.
2. Records a scope-entry event.
3. Analyzes the block's statements.
4. Records a scope-exit event.
5. Exits the scope.

This allows declarations and references to follow the language's nested-scope rules.

### 6.8 Semantic Error Handling

The semantic error system is defined in `src/semantic/error.rs`.

The implemented error categories include:

- Duplicate declaration.
- Undeclared variable.
- Type mismatch.
- Invalid unary operation.
- Invalid binary operation.
- Non-Boolean condition.

Each `SemanticError` contains:

- Error kind.
- AST node ID.
- Source span.

The analyzer collects semantic errors rather than terminating at the first error.

---

## 7. Semantic Analysis Results and Events

### 7.1 SemanticResult

The analyzer returns a `SemanticResult` containing the information gathered during analysis.

Its principal fields are:

| Field              | Purpose                                    |
| ------------------ | ------------------------------------------ |
| `expression_types` | Maps expression node IDs to semantic types |
| `resolved_symbols` | Maps AST node IDs to resolved symbol IDs   |
| `symbols`          | Contains symbol records                    |
| `scopes`           | Contains scope records                     |
| `events`           | Contains ordered semantic events           |
| `errors`           | Contains semantic errors                   |

This result separates semantic information from the AST itself.

The AST describes the structure of the program, while the semantic result describes information discovered by analyzing that structure.

### 7.2 Semantic Events

The event system is defined in `src/semantic/events.rs`.

The analyzer records events describing important semantic operations.

Implemented event categories:

| Event              | Meaning                                   |
| ------------------ | ----------------------------------------- |
| `ScopeEntered`     | A new scope is entered                    |
| `ScopeExited`      | A scope is exited                         |
| `VariableDeclared` | A variable is successfully declared       |
| `VariableResolved` | A variable reference is resolved          |
| `ExpressionTyped`  | An expression is assigned a semantic type |
| `ErrorReported`    | A semantic error is reported              |

Events are stored in the order they are generated.

They provide a trace of semantic analysis and can support future compiler visualization, debugging, and analysis tools.

---

## 8. Compiler Driver and Report Generation

**Status: Implemented**

The compiler's main driver coordinates the implemented compiler stages.

The current entry point reads the source program from `test.nxs`.

### 8.1 Compilation Flow

The driver performs the following operations:

1. Reads the NEXUS source file.
2. Runs lexical analysis.
3. Generates the lexical report.
4. Runs syntax analysis using the scanner's token sequence.
5. Generates the parser report.
6. Checks whether lexical and syntax errors occurred.
7. Runs semantic analysis only when both earlier stages have no errors.
8. Generates the semantic report when semantic analysis runs.
9. Generates TAC when semantic analysis completes without errors.
10. Validates the generated IR before optimization.
11. Optimizes valid IR and validates the optimized IR again.
12. Writes the IR, diagnostics, validation results, and optimization statistics to `ir.txt`.

The current flow is:

```mermaid
flowchart TD
    A["Read test.nxs"] --> B["Lexical Analysis"]
    B --> C["Generate lexer.txt"]
    B --> D["Syntax Analysis"]
    D --> E["Generate parser.txt"]
    E --> F{"Lexical and syntax errors?"}
    F -->|Yes| G["Skip Semantic Analysis"]
    F -->|No| H["Run Semantic Analyzer"]
    H --> I["Generate semantic.txt"]
```

### 8.2 Generated Reports

The current implementation generates three report files:

| File           | Contents                                                                                                                        |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `lexer.txt`    | Recognized tokens and lexical diagnostics.                                                                                      |
| `parser.txt`   | Parsing results and syntax diagnostics.                                                                                         |
| `semantic.txt` | Symbol table, scopes, expression types, resolved references, events, and semantic diagnostics.                                 |
| `ir.txt`       | Generated TAC, IR-generation diagnostics, initial and optimized validation results, and optimization statistics.               |

The semantic report includes:

- Symbol information, including IDs, names, types, scope IDs, and declaration positions.
- Scope information, including IDs, parent scopes, and child scopes.
- Expression types ordered by AST node ID.
- Resolved variable references.
- Semantic events in their recorded order.
- Semantic errors with source locations and node IDs.
- An analysis summary.

If lexical or syntax errors occur, semantic analysis is skipped. The semantic report explains why the stage was skipped.

### 8.3 Compilation Versus Execution

The current compiler performs front-end analysis, generates TAC, validates the IR, and applies the implemented optimization passes.

It does not yet:

- Generate bytecode.
- Execute NEXUS programs in a virtual machine.

The output of `print` statements is represented as IR instructions; it is not yet produced by executing a NEXUS program in a runtime environment.

---

## 9. Three-Address Code

**Status: Implemented**

The TAC representation and generation process are described in [Section 2.4](#24-intermediate-representation). The formatter converts the structured IR into readable three-address instructions for `ir.txt`.

For example, a source expression such as `a + b` is represented using an explicit temporary before its result is assigned or used. Control flow is represented using labels and jump instructions.

The formatter is a reporting facility; optimization and validation operate on the structured IR, not on formatted text.

---

## 10. Code Optimization

**Status: Implemented**

The implemented optimization passes and their behavior are described in [Section 2.6](#26-code-optimization).

The optimizer runs constant folding, constant propagation, and dead code elimination repeatedly until the passes reach a fixed point (an iteration in which none of the passes makes a change).

## 11. Bytecode Instruction Set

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

---

## 12. Virtual Machine Architecture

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

---

## 13. Worked Front-End Example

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

### Stage 3: Semantic Analysis

The semantic analyzer processes the AST.

For the declaration:

1. It determines that the initializer `20` has type `Int`.
2. It checks that this matches the declared type `Int`.
3. It registers `age` in the global scope.

For the print expression:

1. It resolves the identifier `age` to its symbol.
2. It determines that `age` has type `Int`.
3. It determines that `2 * 3` has type `Int`.
4. It determines that adding the two integer expressions produces an `Int`.

The semantic result therefore contains the variable symbol, resolved identifier reference, expression types, scope information, and semantic events.

No semantic errors are expected for this example.

### Intermediate Representation

For a source program that passes semantic analysis, the compiler generates TAC instructions. The IR is validated before optimization, optimized, and validated again. The exact generated instructions depend on the source program and its resolved symbol IDs.

### Later Stages

Bytecode generation and virtual-machine execution will be implemented in later stages.

---

## 14. Testing Strategy

The compiler uses Rust unit tests to verify individual components and their behavior.

### 14.1 Lexer Tests

Lexer tests cover:

- Recognition of keywords and identifiers.
- Integer, floating-point, Boolean, and string literals.
- Operators and punctuation.
- Single-line and block comments.
- String escape handling.
- Invalid characters and malformed literals.
- Error recovery and source positions.

### 14.2 Parser Tests

Parser tests cover:

- Valid declarations and statements.
- All currently supported statement forms.
- Nested blocks and control-flow constructs.
- Expression parsing, precedence, and associativity.
- AST structure and literal preservation.
- Invalid syntax and expected-token reporting.
- Error recovery and preservation of later valid statements.
- Syntax that is lexically recognized but not yet supported by the parser.

### 14.3 Semantic Tests

Semantic tests cover:

- Literal and expression type determination.
- Valid and invalid unary operations.
- Valid and invalid binary operations.
- Variable declaration and initializer compatibility.
- Duplicate declarations.
- Undeclared variable references.
- Assignment validation.
- Nested scopes and shadowing.
- Scope visibility and resolution.
- Boolean condition validation.
- Error collection and recovery.
- Semantic events and analysis results.

### 14.4 Integration Testing

The compiler driver is tested using NEXUS source programs.

Integration tests verify that:

- The source file is read correctly.
- Lexer and parser reports are generated.
- Semantic analysis runs when earlier stages succeed.
- Semantic analysis is skipped when lexical or syntax errors occur.
- Semantic reports contain the expected symbols, scopes, expression types, references, events, and diagnostics.
- IR generation produces the expected instructions for supported statements and expressions.
- Initial and optimized IR validation accept well-formed generated programs.
- Optimization preserves required control-flow instructions and observable operations.

Unit tests and integration tests are both important: unit tests isolate individual components, while integration tests verify that the components work together.

---

## 15. Architecture Design Principles

The NEXUS compiler follows these design principles:

1. **Modularity:** Each compiler stage has a clearly defined responsibility.
2. **Separation of concerns:** Lexical, syntactic, semantic, and runtime operations remain separate.
3. **Error reporting:** Errors provide useful source-location and diagnostic information.
4. **Maintainability:** Components should be understandable and independently testable.
5. **Incremental development:** Each stage is implemented and tested before integration with the next.
6. **Structured representations:** The AST and later intermediate representations separate program meaning from source formatting.
7. **Extensibility:** Semantic results and structured events provide information that later stages and visualization tools can reuse.

---

**End of NEXUS Compiler Architecture**
