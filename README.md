# NEXUS

NEXUS is a statically typed programming language and compiler implemented in Rust. It transforms `.nxs` source programs through lexical analysis, syntax analysis, semantic analysis, intermediate representation generation, optimization, bytecode generation, and execution on a custom virtual machine.

The project focuses on implementing a complete, modular compiler pipeline with explicit intermediate representations, validation checkpoints, diagnostic reporting, and a custom runtime.

## 1. Project Objectives

The main objectives of NEXUS are to:

- Design a small, consistent, statically typed programming language.
- Implement lexical and syntax analysis.
- Construct and process an Abstract Syntax Tree (AST).
- Implement semantic analysis, symbol management, and lexical scoping.
- Generate Three-Address Code (TAC) as an intermediate representation.
- Implement intermediate-code optimization techniques.
- Design and generate bytecode for a custom virtual machine.
- Validate intermediate code and bytecode before execution.
- Execute programs using a stack-based virtual machine.
- Provide meaningful diagnostics and reports for the compilation stages.

## 2. Implementation Status

The following components are implemented:

| Component | Responsibility |
|---|---|
| Command-line interface | Accepts source-file arguments and provides help and version information. |
| Lexical analysis | Converts source characters into tokens and reports lexical errors. |
| Syntax analysis | Parses tokens and constructs an AST. |
| Semantic analysis | Checks declarations, identifiers, scopes, and type compatibility. |
| Symbol table | Maintains symbols and lexical scope information. |
| Intermediate representation | Generates Three-Address Code from the validated AST. |
| IR validation | Checks intermediate-code consistency before and after optimization. |
| Code optimization | Performs constant folding, constant propagation, and dead-code elimination. |
| Bytecode generation | Converts optimized IR into virtual-machine instructions. |
| Bytecode validation | Checks bytecode structure, slot references, jump targets, and stack behavior. |
| Virtual machine | Executes validated bytecode and collects program output. |
| Diagnostic reports | Generates text reports for the compilation stages. |
| Windows installation | Provides a PowerShell-based click-to-install process. |

## 3. Supported Language Features

### 3.1 Data Types

NEXUS currently supports four primitive types:

| Type | Description | Example |
|---|---|---|
| `int` | Integer values | `let age: int = 20;` |
| `float` | Floating-point values | `let height: float = 1.75;` |
| `bool` | Boolean values | `let active: bool = true;` |
| `string` | Text values | `let name: string = "NEXUS";` |

Variables use explicit type declarations.

### 3.2 Statements

Supported statements include:

- Typed variable declarations using `let`.
- Variable assignments.
- Compound assignments.
- Prefix and postfix increment/decrement statements.
- `print` statements.
- Conditional statements using `if` and optional `else`.
- `while` loops.
- Blocks and nested blocks.

### 3.3 Expressions and Operators

**Arithmetic operators**

`+`, `-`, `*`, `/`, `%`

**Comparison operators**

`<`, `>`, `<=`, `>=`

**Equality operators**

`==`, `!=`

**Logical operators**

`&&`, `||`, `!`

**Assignment operators**

`=`, `+=`, `-=`, `*=`, `/=`, `%=`

**Increment and decrement**

`++`, `--`

The language supports prefix and postfix increment/decrement expressions. These operations are restricted to integer variables.

### 3.4 Lexical Features

- Identifiers and reserved keywords.
- Integer and floating-point literals.
- Boolean literals.
- Single-quoted and double-quoted strings.
- Supported string escape sequences.
- Single-line comments (`//`).
- Block comments (`/* ... */`).
- Whitespace handling.
- Source-position tracking.
- Lexical error reporting and recovery.

### 3.5 Semantic Features

- Variable declaration and duplicate-declaration checking.
- Undeclared-variable detection.
- Nested lexical scopes.
- Variable shadowing.
- Identifier resolution.
- Strict type checking.
- Unary and binary operator validation.
- Boolean condition validation for `if` and `while`.
- Semantic error collection with source locations.

### 3.6 Type Compatibility

NEXUS uses strict type compatibility rules. It does not perform general implicit conversions between numeric types.

For example, mixing an `int` and a `float` in an arithmetic expression is not allowed.

String concatenation is a special case: when either operand of `+` is a string, the other supported value is converted to its textual representation. The result is a string.

Increment and decrement operations apply only to integer variables.

## 4. Compiler Architecture

NEXUS uses a sequential compiler pipeline. Each stage processes a structured representation and passes its result to the next required stage.

```text
Source File (.nxs)
       |
       v
Lexical Analysis
       |
       v
Syntax Analysis
       |
       v
Semantic Analysis
       |
       v
Intermediate Representation Generation
       |
       v
IR Validation
       |
       v
IR Optimization
       |
       v
Optimized IR Validation
       |
       v
Bytecode Generation
       |
       v
Bytecode Validation
       |
       v
Virtual Machine Execution
       |
       v
Program Output
```

### 4.1 Intermediate Representation

The compiler generates Three-Address Code (TAC) as an intermediate representation.

The IR represents operations using instructions such as moves, unary operations, binary operations, printing, labels, and conditional or unconditional jumps.

### 4.2 Optimization

The current optimizer implements three optimization techniques:

- **Constant folding:** evaluates eligible constant expressions during compilation.
- **Constant propagation:** substitutes known constant values where applicable.
- **Dead-code elimination:** removes instructions identified as unnecessary.

The optimizer repeats its passes until no further changes are produced. The resulting IR is validated again before bytecode generation.

### 4.3 Bytecode and Virtual Machine

The bytecode generator translates optimized IR into instructions for the NEXUS virtual machine.

The VM uses:

- An operand stack for intermediate expression evaluation.
- Numbered storage slots for variables and temporary values.
- An instruction pointer to track execution.
- A defined opcode set for arithmetic, logic, memory access, printing, and control flow.

The generated bytecode is validated before execution. The current compiler passes the bytecode directly to the VM in memory; it does not produce a persistent bytecode executable or binary file.

## 5. Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Compiler, bytecode tools, and virtual-machine implementation. |
| Cargo | Building, testing, and packaging the Rust project. |
| Rust standard library | File operations, collections, formatting, and command-line argument handling. |
| Git | Version control and development history. |
| PowerShell | Windows installation and end-to-end test automation. |
| Markdown and Mermaid | Technical documentation and architecture diagrams. |

The core compiler does not require third-party Rust dependencies.

## 6. Installation and Setup

NEXUS can be built from source or installed using the provided Windows installer.

### 6.1 Prerequisites for Building from Source

- Rust toolchain.
- Cargo.
- Git.

Install Rust using the [official Rust installation instructions](https://www.rust-lang.org/tools/install).

### 6.2 Clone the Repository

```bash
git clone 'https://github.com/AzariaSW/NEXUS'
cd NEXUS
```

### 6.3 Build the Project

```bash
cargo build
```

For an optimized release build:

```bash
cargo build --release --locked
```

The release executable is generated at:

```text
target/release/nexus.exe
```

### 6.4 Run the Tests

```bash
cargo test
```

### 6.5 Install Using Cargo

From the project root:

```bash
cargo install --path . --locked
```

Cargo installs the executable into its configured binary directory. Ensure that this directory is included in the user's `PATH`.

### 6.6 Windows Click-to-Install

The project includes a Windows installer under the `installer/` directory.

The standalone distribution is structured as follows:

```text
NEXUS-Distribution/
├── nexus.exe
└── installer/
    ├── install.bat
    └── install.ps1
```

To install:

1. Extract the distribution folder.
2. Open the `installer` directory.
3. Run `install.bat`.
4. Follow the installer instructions.
5. Open a new terminal after installation.

The installer places NEXUS in the current user's local application programs directory and adds the installation directory to the user's `PATH`. Administrator privileges are not required.

Verify the installation:

```powershell
nexus --version
```

Display available commands:

```powershell
nexus --help
```

## 7. Using NEXUS

NEXUS accepts a `.nxs` source-file path as a command-line argument.

### 7.1 Example Program

Create a file named `program.nxs`:

```nexus
// Variable declarations
let age: int = 20;
let height: float = 1.75;
let active: bool = true;
let name: string = "NEXUS";

// Expressions and assignments
let nextAge: int = age + 1;
age = nextAge;

// Compound assignment
age += 1;

// Output
print("Hello, " + name);
print("Age: " + age);
print("Height: " + height);
print(active);

// Conditional statement
if (age >= 18) {
    print("Adult");
} else {
    print("Minor");
}

// While loop
let count: int = 0;

while (count < 3) {
    print(count);
    count++;
}
```

### 7.2 Run a Program

Using the primary command:

```powershell
nexus run program.nxs
```

The compiler also supports a shorthand form:

```powershell
nexus program.nxs
```

Both commands compile and execute the specified source program.

### 7.3 Command-Line Options

| Command | Description |
|---|---|
| `nexus run <file.nxs>` | Compile and execute a source file. |
| `nexus <file.nxs>` | Shorthand for running a source file. |
| `nexus --help` | Display command usage information. |
| `nexus -h` | Short form of help. |
| `nexus --version` | Display the compiler version. |
| `nexus -V` | Short form of version. |

## 8. Generated Diagnostic Reports

For a source file named `program.nxs`, NEXUS generates five text reports in a directory named 'program_reports' which is alongside the source file:

| Report | Contents |
|---|---|
| `program_lexer.txt` | Recognized tokens, literal information, source positions, and lexical errors. |
| `program_parser.txt` | AST structure and syntax diagnostics. |
| `program_semantic.txt` | Symbol table, scopes, expression types, resolved references, semantic events, and semantic errors. |
| `program_ir.txt` | Generated TAC, optimization information, and IR validation results. |
| `program_bytecode.txt` | Bytecode instructions, slot information, validation results, and execution-related information. |

These reports are diagnostic artifacts intended to make the compiler's internal processing easier to inspect.

The bytecode report is human-readable text. It is not a serialized bytecode file.

## 9. Error Handling

NEXUS reports errors at multiple stages of compilation.

| Error category | Examples |
|---|---|
| Lexical errors | Unexpected characters, invalid escape sequences, unterminated strings, malformed numeric literals, and unterminated block comments. |
| Syntax errors | Missing delimiters, unexpected tokens, and malformed statements. |
| Semantic errors | Duplicate declarations, undeclared identifiers, type mismatches, and invalid operations. |
| IR errors | Invalid or inconsistent intermediate instructions. |
| Bytecode errors | Invalid slot references, jump targets, operand types, or stack behavior. |
| Runtime errors | Execution-time failures such as division by zero or invalid runtime operations. |

Where possible, diagnostics retain source-location information so that errors can be related to the original program.

The compiler uses validation checkpoints to prevent invalid intermediate representations or bytecode from reaching later stages.

## 10. Project Documentation

The project includes the following technical documents:

| Document | Description |
|---|---|
| [Language Reference](docs/LANGUAGE_REFERENCE.md) | Language syntax, grammar, tokens, types, operators, precedence, and semantic rules. |
| [Compiler Architecture](docs/COMPILER_ARCHITECTURE.md) | Requirements, architecture, compiler components, design decisions, algorithms, quality attributes, and testing strategy. |

## 11. Current Limitations

NEXUS is a deliberately small language and compiler. The following features are not currently implemented:

- General-purpose functions and function calls.
- Function parameters and return values.
- Arrays and collections.
- User-defined types and structures.
- Modules and import mechanisms.
- Interactive input statements.
- A standard library.
- File and network operations from NEXUS programs.
- Native machine-code generation.
- Persistent bytecode serialization and loading.
- A debugger and language-server protocol implementation.

These are possible future language or compiler extensions, not features of the current implementation.

---

**NEXUS — A compiler built from the ground up.**