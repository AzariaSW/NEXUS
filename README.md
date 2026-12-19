# NEXUS

NEXUS is a small, statically typed programming language and compiler implemented in Rust. It is designed to demonstrate the fundamental stages of compiler construction, from lexical analysis and parsing to intermediate-code optimization, bytecode generation, and execution on a custom virtual machine.

NEXUS uses a multi-stage compilation pipeline and a stack-based virtual machine with slot-based variable storage.

## Project Objectives

- Design a simple and consistent programming language.
- Implement a compiler using Rust.
- Perform lexical and syntax analysis.
- Construct and analyze an Abstract Syntax Tree (AST).
- Implement symbol tables, lexical scopes, and semantic type checking.
- Generate an intermediate representation using Three-Address Code (TAC).
- Apply intermediate-code optimization techniques.
- Generate and validate virtual-machine bytecode.
- Execute compiled programs using a custom virtual machine.
- Provide diagnostic reports for the different compilation stages.

## Features and Implementation Status

| Component                   | Status      | Description                                                            |
| --------------------------- | ----------- | ---------------------------------------------------------------------- |
| Lexical analysis            | Implemented | Token recognition, comments, literals, and recoverable lexical errors. |
| Syntax analysis             | Implemented | Recursive-descent parsing and AST construction.                        |
| Semantic analysis           | Implemented | Symbol resolution, scope management, and type checking.                |
| Intermediate representation | Implemented | TAC generation and IR validation.                                      |
| Code optimization           | Implemented | Constant folding, constant propagation, and dead-code elimination.     |
| Bytecode generation         | Implemented | Translation of optimized IR into VM instructions.                      |
| Bytecode validation         | Implemented | Slot, jump, operand-stack, and type-consistency validation.            |
| Virtual machine             | Implemented | Executes validated bytecode using a stack-based execution model.       |
| CLI                         | Implemented | Source-file execution, help, version, and diagnostic reports.          |

## Supported Language Features

### Data Types

NEXUS currently supports four primitive data types:

- `int` — integer values.
- `float` — floating-point values.
- `bool` — Boolean values (`true` and `false`).
- `string` — text values.

### Statements

- Typed variable declarations.
- Variable assignments, including compound assignments (`+=`, `-=`, `*=`, `/=`, `%=`).
- Prefix and postfix integer increment/decrement as statements and expressions (`++x`, `x++`, `--x`, `x--`). Postfix returns the previous value; prefix returns the updated value.

Example: `print(value++);` prints the value before incrementing, while `print(++value);` increments first and prints the updated value.
- Print statements.
- Conditional statements (`if` and optional `else`).
- `while` loops.
- Blocks and nested blocks.

### Expressions and Operators

- Integer, floating-point, Boolean, and string literals.
- Variable references.
- Parenthesized expressions.
- Prefix and postfix increment/decrement expressions (`++x`, `x++`, `--x`, `x--`); postfix returns the previous value and prefix returns the updated value.
- Unary negation (`-`) and logical NOT (`!`).
- Arithmetic operators: `+`, `-`, `*`, `/`, `%`.
- Comparison operators: `<`, `>`, `<=`, `>=`.
- Equality operators: `==`, `!=`.
- Logical operators: `&&`, `||`.

### String Concatenation

The `+` operator supports string concatenation. When either operand is a string, the other operand is converted to its textual representation.

```nexus
let age: int = 20;
let price: float = 2.5;
let active: bool = true;

print("Age: " + age);
print("Price: " + price);
print(active + " is active");
```

This produces:

```text
Age: 20
Price: 2.5
true is active
```

When neither operand is a string, arithmetic addition requires compatible numeric operands.

### Lexical Features

- Identifiers and keywords.
- Single-quoted and double-quoted strings.
- String escape sequences.
- Single-line comments (`//`).
- Block comments (`/* ... */`).
- Whitespace handling.
- Lexical error reporting and recovery.

### Semantic Features

- Variable declaration and duplicate-declaration checking.
- Undeclared-variable detection.
- Nested lexical scopes and variable shadowing.
- Variable resolution.
- Static type checking.
- Operator and operand compatibility checking.
- Boolean condition validation for `if` and `while`.
- Semantic error reporting with source locations.

**Operator constraints:** Increment and decrement currently update `int` variables only. Compound assignments follow the same type rules as their expanded assignment expressions.

## Compiler Architecture

NEXUS processes source programs through the following stages:

1. **Lexical Analysis:** Converts source characters into tokens.
2. **Syntax Analysis:** Parses tokens and constructs an AST.
3. **Semantic Analysis:** Checks declarations, scopes, references, and types.
4. **IR Generation:** Translates the AST into Three-Address Code.
5. **IR Validation:** Checks the generated intermediate representation.
6. **IR Optimization:** Applies constant folding, constant propagation, and dead-code elimination.
7. **Post-optimization Validation:** Checks the optimized IR.
8. **Bytecode Generation:** Translates optimized IR into VM instructions.
9. **Bytecode Validation:** Checks bytecode structure, slot references, jump targets, and stack consistency.
10. **VM Execution:** Executes the validated bytecode and produces program output.

The virtual machine uses a stack for intermediate operands and numbered slots for variables and temporary values.

The detailed implementation is described in [Compiler Architecture](docs/COMPILER_ARCHITECTURE.md).

## Technology Stack

| Technology | Purpose                                      |
| ---------- | -------------------------------------------- |
| Rust       | Compiler and virtual-machine implementation  |
| Cargo      | Building, testing, and dependency management |
| Git        | Version control                              |

## Installation and Setup

### Prerequisites

- Rust toolchain
- Cargo
- Git

Install Rust using the [official Rust installation instructions](https://www.rust-lang.org/tools/install).

### Clone the Repository

```bash
git clone <repository-url>
cd nexus
```

### Build the Project

```bash
cargo build
```

### Run the Tests

```bash
cargo test
```

### Format the Code

```bash
cargo fmt
```

## Using NEXUS

NEXUS accepts a `.nxs` source file as a command-line argument.

### 1. Create a Source File

Create a file named `test.nxs` in the project directory.

Example:

```nexus
// Variable declarations
let age: int = 20;
let height: float = 1.75;
let active: bool = true;
let message: string = "Hello NEXUS";

// Arithmetic expressions
let nextAge: int = age + 1;
age = nextAge;
age += 1;
age++;

// String concatenation
print(message + "!");
print("Age: " + age);
print("Height: " + height);
print(active + " is active");

// Conditional statement
if (age >= 18) {
    print("Adult");
} else {
    print("Minor");
}

// While loop
while (age < 23) {
    age = age + 1;
}

print("Final age: " + age);
```

### 2. Run the Compiler

From the project root, execute:

```bash
cargo run -- test.nxs
```

The `--` separates Cargo arguments from arguments passed to the NEXUS application.

You can also provide an absolute or relative source-file path:

```bash
cargo run -- examples/test.nxs
```

### 3. Build and Run the Release Version

Build an optimized executable:

```bash
cargo build --release
```

On Windows, run:

```powershell
.\target\release\nexus.exe test.nxs
```

### 4. Command-Line Options

Display the available usage information:

```bash
cargo run -- --help
```

Display the compiler version:

```bash
cargo run -- --version
```

## Generated Diagnostic Reports

For each source file, NEXUS generates five diagnostic reports in the same directory as the source file.

For `test.nxs`, the generated reports are:

| Report              | Contents                                                                                           |
| ------------------- | -------------------------------------------------------------------------------------------------- |
| `test_lexer.txt`    | Recognized tokens and lexical errors.                                                              |
| `test_parser.txt`   | Abstract Syntax Tree and syntax errors.                                                            |
| `test_semantic.txt` | Symbol table, scopes, expression types, resolved references, semantic events, and semantic errors. |
| `test_ir.txt`       | Generated intermediate representation, optimization results, and validation information.           |
| `test_bytecode.txt` | Bytecode generation, validation, VM execution information, and program output.                     |

These files are diagnostic reports intended to help inspect the compiler's internal stages. The bytecode report is a human-readable text report, not a separately serialized executable bytecode file.

## Error Handling

NEXUS reports errors encountered during compilation and execution.

The compiler distinguishes between:

- Lexical errors: invalid characters, malformed literals, and other tokenization problems.
- Syntax errors: violations of the language grammar.
- Semantic errors: invalid declarations, unresolved variables, and incompatible types.
- IR and bytecode validation errors: invalid intermediate or bytecode representations.
- Runtime errors: errors encountered during virtual-machine execution.

When an earlier compilation stage fails, later stages that depend on it are skipped.

The command-line application returns a failure exit code when compilation or execution fails.

## Project Documentation

| Document                                               | Description                                                                                               |
| ------------------------------------------------------ | --------------------------------------------------------------------------------------------------------- |
| [Language Reference](docs/LANGUAGE_REFERENCE.md)       | Language syntax, grammar, tokens, data types, operators, precedence, and semantic rules.                  |
| [Compiler Architecture](docs/COMPILER_ARCHITECTURE.md) | Compiler pipeline, AST, semantic analysis, IR, optimizations, bytecode, and virtual-machine architecture. |

## Project Limitations

NEXUS is intentionally limited in scope. The following features are not currently implemented:

- Functions and function calls.
- Arrays and collections.
- User-defined data types.
- User input facilities.
- A standard library.
- Persistent bytecode serialization and loading.
- A debugger or language-server integration.

The compiler currently executes generated bytecode directly in memory through its virtual machine.

---

**NEXUS — A compiler built from the ground up.**
