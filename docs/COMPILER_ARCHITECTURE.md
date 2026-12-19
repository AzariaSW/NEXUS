# Design and Architecture of NEXUS Compiler

**Project:** NEXUS Programming Language and Compiler  
**Implementation language:** Rust  
**Architecture type:** Local, single-process compiler with a multi-stage compilation pipeline  
**Document purpose:** Software Design and Architecture project report

---

## Table of Contents

1. [Introduction](#1-introduction)
2. [Requirements Analysis](#2-requirements-analysis)
3. [System Design](#3-system-design)
   - [Architectural Styles and Patterns](#31-architectural-styles-and-patterns)
   - [System Components](#32-system-components)
   - [Tools and Technologies](#33-tools-and-technologies)
   - [UML Diagrams](#34-uml-diagrams)
4. [Software Design](#4-software-design)
   - [Design Principles](#41-design-principles)
   - [Design Patterns](#42-design-patterns)
5. [Low-Level Design](#5-low-level-design)
6. [Quality Attribute Analysis and Architectural Trade-offs](#6-quality-attribute-analysis-and-architectural-trade-offs)
7. [Testing and Verification Strategy](#7-testing-and-verification-strategy)
8. [Limitations and Future Improvements](#8-limitations-and-future-improvements)
9. [Conclusion](#9-conclusion)

---

# 1. Introduction

## 1.1 Purpose

NEXUS is a small, statically typed programming language and compiler implemented in Rust. The purpose of the project is to design a language with a defined syntax and type system, then implement the major stages that transform a source program into executable instructions for a custom virtual machine (VM).

The project is also an applied study of compiler construction and software architecture. Its implementation demonstrates how a large transformation task can be divided into components with explicit responsibilities and intermediate representations.

## 1.2 Problem Statement

A compiler must do more than recognize valid words in a source file. It must determine whether the source follows the language grammar, whether identifiers and operations are meaningful, and how to translate the program into operations that a runtime can execute. Combining all these responsibilities in one large routine would make the compiler difficult to understand, test, debug, and extend.

NEXUS addresses this problem by organizing compilation into distinct stages. Each stage consumes a structured result from the preceding stage, performs a defined transformation or validation, and produces information for the next stage. The compiler also provides diagnostics and reports so that users can identify problems in their programs and inspect intermediate compilation results.

## 1.3 Objectives

The objectives of NEXUS are to:

1. Design a small and consistent statically typed programming language.
2. Implement a lexer that recognizes tokens and reports lexical errors.
3. Implement a parser that constructs an Abstract Syntax Tree (AST).
4. Implement semantic analysis, symbol management, scope handling, and type checking.
5. Translate validated ASTs into Three-Address Code (TAC).
6. Apply intermediate-representation optimizations while preserving program behavior.
7. Generate bytecode for a custom stack-based virtual machine.
8. Validate bytecode before execution.
9. Execute bytecode and report runtime errors with source context.
10. Produce compiler reports and maintain tests for individual stages and complete programs.

## 1.4 Scope

### In scope

The current implementation supports:

- Source files with the `.nxs` extension.
- `int`, `float`, `bool`, and `string` values.
- Typed variable declarations and assignments.
- `print` statements.
- `if` / `else`, `while`, and nested blocks.
- Arithmetic, comparison, equality, and logical expressions.
- Unary negation and logical NOT.
- Prefix and postfix integer increment/decrement expressions.
- Compound assignment operators.
- Single-line and block comments.
- Single- and double-quoted strings with supported escape sequences.
- Lexical, syntax, semantic, IR, bytecode-validation, and runtime diagnostics.
- TAC generation, optimization, bytecode generation, bytecode validation, and VM execution.
- Text reports generated in one directory.

### Out of scope

The current language and runtime do not provide general-purpose functions, arrays, user-defined structures/classes, modules/imports, file or network I/O from NEXUS programs, interactive input statements, or a native machine-code backend. These are possible extensions, not current requirements.

## 1.5 Stakeholders

| Stakeholder | Interest / responsibility |
|---|---|
| Student development team | Designs, implements, tests, documents, and maintains NEXUS. |
| Course instructor / evaluator | Evaluates the compiler, its architecture, implementation, and documentation. |
| NEXUS programmer (end user) | Writes `.nxs` programs and uses compiler diagnostics and output. |
| Future contributor | Extends language features, compiler stages, optimizations, or runtime behavior. |

## 1.6 Definitions and Abbreviations

| Term | Meaning |
|---|---|
| AST | Abstract Syntax Tree; structured representation of source syntax. |
| TAC / IR | Three-Address Code / Intermediate Representation; simplified instructions between source analysis and bytecode generation. |
| VM | Virtual Machine; executes NEXUS bytecode. |
| Opcode | An operation encoded in a bytecode instruction. |
| Symbol | A declared variable and its semantic information. |
| Scope | A region that determines the visibility of declarations. |
| Tactic | An architectural design decision used to improve a quality attribute. |
| Pattern | A reusable architectural or software design solution to a recurring problem. |

---

# 2. Requirements Analysis

This section records the functional and non-functional requirements that guide the architecture. The requirements describe the current project scope; they are not claims that NEXUS is a production-grade compiler.

## 2.1 Functional Requirements

| ID | Requirement | Expected behavior |
|---|---|---|
| FR-01 | Read source file | The CLI accepts one `.nxs` source-file path and reads its contents. |
| FR-02 | Validate command arguments | The CLI provides help/version output and rejects missing, extra, or unsupported arguments. |
| FR-03 | Lexical analysis | Convert source characters into tokens, retaining lexemes, literal values, and source positions. |
| FR-04 | Lexical diagnostics | Detect malformed tokens and collect recoverable lexical errors. |
| FR-05 | Syntax analysis | Parse tokens and construct a `Program` AST for supported language constructs. |
| FR-06 | Syntax diagnostics | Report expected/found token information and attempt statement-level recovery. |
| FR-07 | Semantic analysis | Resolve names, enforce scopes, validate types and operators, and collect semantic errors. |
| FR-08 | Symbol and scope management | Track symbol IDs, declared types, declaration spans, and parent/child scope relationships. |
| FR-09 | IR generation | Translate a semantically valid AST into TAC instructions. |
| FR-10 | IR validation | Check generated IR consistency before optimization and after optimization. |
| FR-11 | IR optimization | Apply constant folding, constant propagation, and dead-code elimination. |
| FR-12 | Bytecode generation | Translate validated optimized IR into VM instructions and slot mappings. |
| FR-13 | Bytecode validation | Validate slot references, jump targets, instruction operands, and stack-type behavior. |
| FR-14 | Program execution | Execute validated bytecode in the custom stack-based VM. |
| FR-15 | Runtime diagnostics | Detect runtime failures such as invalid stack/slot use, division by zero, and arithmetic errors, and retain source context where available. |
| FR-16 | Report generation | Generate five diagnostic text reports for a source file inside a dedicated sibling directory named after the source file. |
| FR-17 | Program output | Display the output produced by NEXUS `print` instructions. |

## 2.2 Non-Functional Requirements

| ID | Quality attribute | Requirement / design target |
|---|---|---|
| NFR-01 | Modifiability | A language or compiler-stage change should normally be localized to the responsible module and its explicit interfaces. |
| NFR-02 | Testability | Lexer, parser, semantic analyzer, optimizer passes, validators, bytecode generator, and VM should be testable independently. |
| NFR-03 | Reliability / correctness | A stage must not pass an invalid result to a dependent stage when its validation detects errors. |
| NFR-04 | Diagnosability | Errors should include meaningful messages and source positions or originating AST/IR/bytecode context where available. |
| NFR-05 | Performance | The compiler should avoid unnecessary transformations and use efficient in-memory representations for the intended small language. |
| NFR-06 | Maintainability | Modules, data structures, and stage boundaries should be understandable and documented. |
| NFR-07 | Portability | The Rust/Cargo project should be buildable on supported Rust toolchain platforms without platform-specific compiler logic. |
| NFR-08 | Usability | The CLI should give clear usage information, actionable diagnostics, and predictable report locations. |

## 2.3 Constraints

- The implementation language is Rust and the build system is Cargo.
- NEXUS is a local command-line application; the current architecture does not require a network service, database, or graphical interface.
- The language has a deliberately limited set of types and statements.
- The VM is custom and stack-based, with variable and temporary values assigned to numbered slots.
- The compiler uses in-memory stage outputs; the bytecode report is a human-readable report and the executable bytecode is passed to the VM in memory.
- Floating-point output follows the runtime's numeric formatting and may expose ordinary binary floating-point representation artifacts. This does not by itself mean the compilation or arithmetic stage failed.

## 2.4 Assumptions

- A user supplies a syntactically valid `.nxs` path for successful compilation.
- The Rust toolchain and Cargo are installed and available in the environment.
- The input program is small enough for the compiler's in-memory AST, IR, bytecode, and VM structures.
- Compiler reports are diagnostic artifacts; the VM's program output is a separate runtime result.

---

# 3. System Design

## 3.1 Architectural Styles and Patterns

### 3.1.1 Selected primary pattern: Pipe-and-Filter

**Course classification:** Architectural pattern (Chapter 3).

**Context and problem.** A compiler repeatedly transforms program information. Lexical analysis turns characters into tokens; parsing turns tokens into an AST; semantic analysis enriches and validates the AST; IR generation converts the validated program into lower-level instructions; optimization transforms the IR; bytecode generation converts the optimized representation into VM instructions; and the VM executes those instructions. If these transformations were combined in one component, each concern would become harder to modify and test independently.

**Solution in NEXUS.** NEXUS uses a sequential Pipe-and-Filter organization. Each compiler stage acts as a filter: it receives an input representation, performs its transformation, and produces an output representation or diagnostics. The connectors are in-process data handoffs (function calls and returned Rust structures), not network pipes or operating-system processes.

```mermaid
flowchart TD
    A["NEXUS Source (.nxs)"] --> B["Lexical Analysis"]
    B --> C["Syntax Analysis"]
    C --> D{"Lexical and syntax errors?"}

    D -->|Yes| E["Generate diagnostic reports"]
    D -->|No| F["Semantic Analysis"]

    F --> G{"Semantic errors?"}
    G -->|Yes| E
    G -->|No| H["TAC Generation"]

    H --> I["Initial IR Validation"]
    I --> J{"IR valid?"}
    J -->|No| E
    J -->|Yes| K["IR Optimization"]

    K --> L["Optimized IR Validation"]
    L --> M{"Optimized IR valid?"}
    M -->|No| E
    M -->|Yes| N["Bytecode Generation"]

    N --> O["Bytecode Validation"]
    O --> P{"Bytecode valid?"}
    P -->|No| E
    P -->|Yes| Q["Stack-Based Virtual Machine"]

    Q --> R["Program Output or Runtime Error"]
    E --> S["Compiler Reports"]
    R --> S
```

**Why this pattern was chosen.**

1. **Natural fit to compilation:** compiler stages already form an ordered transformation sequence, so Pipe-and-Filter describes the actual execution model rather than imposing an unrelated abstraction.
2. **Separation of concerns:** tokenization, grammar recognition, type checking, optimization, code generation, and execution have different responsibilities.
3. **Independent verification:** intermediate representations can be inspected and validated at stage boundaries.
4. **Modifiability:** an optimization pass or a stage implementation can be changed without rewriting the VM, provided its input/output contract remains stable.
5. **Reuse and learning value:** each stage is a clear unit for unit tests and coursework demonstrations.

**Consequences and trade-offs.** The pattern introduces intermediate data structures and conversion work, and the pipeline has ordering constraints. A stage cannot run successfully if a required earlier stage has failed. The compiler therefore gates later stages on error and validation results. The stages are sequential in the current implementation; the theoretical possibility of parallel filters is not used because the stages depend on preceding results.

### 3.1.2 Supporting organization: Layered decomposition

**Course classification:** Architectural pattern (Chapter 3), used as a supporting structural view rather than as a claim that every runtime operation follows a strict textbook layer stack.

NEXUS also groups related modules into cohesive subsystems: lexical, syntactic, semantic, intermediate representation, bytecode, and virtual-machine modules. The CLI driver coordinates these subsystems. Within a subsystem, related types and algorithms are grouped together and exposed through Rust module interfaces.

**Why it was selected.** The layered view complements Pipe-and-Filter: Pipe-and-Filter explains the order and transformation of data, while modular/layered decomposition explains where related responsibilities live in the codebase. This makes the source tree navigable and helps keep lexer details out of the VM and VM execution details out of semantic analysis.

**Trade-offs.** Module boundaries create some coupling through shared types (for example, AST nodes and source spans are referenced by later stages). The design therefore aims for one-way stage dependencies and stable intermediate structures. It is not a distributed multi-tier architecture: all stages execute in one process.

### 3.1.3 Architectural patterns considered but not selected

| Course pattern | Why it is not the right primary architecture for current NEXUS |
|---|---|
| Broker | NEXUS is a local, single-process compiler. There are no distributed service providers that need a broker for discovery or remote invocation. A broker would add indirection and complexity without solving a current problem. |
| Model–View–Controller (MVC) | The current user interface is a command-line interface, not an interactive GUI with independently changing model, view, and controller components. MVC would not describe the compiler pipeline. |
| Client–Server | The compiler and VM run locally; there is no separate server providing compilation or execution services. |
| Peer-to-Peer | NEXUS components are not autonomous peers communicating symmetrically. The stages have a defined producer/consumer order. |
| Publish–Subscribe | Semantic events are recorded in an ordered event collection for reporting. They are not currently broadcast through a subscription mechanism to independent observers. |
| Shared-Data | The compiler does not use a central shared database or shared-data store as its dominant communication mechanism. |
| Map–Reduce | Compilation is not a large distributed data-parallel computation. |
| Service-Oriented Architecture | NEXUS does not expose independent network services, service registries, or an enterprise service bus. |
| Multi-Tier | The application is deployed as one local executable, not as components allocated to separate deployment tiers. |

The selected Pipe-and-Filter and supporting modular/layered organization solve the actual problem with less infrastructure and indirection.

## 3.2 System Components

### 3.2.1 Component inventory

| Component | Main source files | Responsibility | Input | Output |
|---|---|---|---|---|
| CLI / compiler driver | `src/main.rs` | Parse CLI arguments, read source, coordinate stages, write reports, set process exit status. | Command-line arguments and source path | Reports, runtime output, exit code |
| Lexer | `src/lexer/` | Scan characters, recognize tokens/literals/comments, track positions, collect lexical errors. | Source text | `ScanResult { tokens, errors }` |
| Parser | `src/parser/` | Parse tokens using recursive descent and precedence levels; build AST and collect parse errors. | Token vector | `Program` AST and parse diagnostics |
| Semantic analyzer | `src/semantic/` | Resolve identifiers, manage scopes, infer expression types, validate statements and operators. | AST | `SemanticResult` |
| Symbol table | `src/semantic/scope.rs`, `symbol_table.rs` | Store symbols/scopes and resolve identifiers through parent scopes. | Declarations and lookup names | Symbol/scope records and resolved IDs |
| IR generator | `src/ir/generator.rs` | Lower AST constructs into TAC instructions using semantic results. | AST and semantic result | `IrProgram` and generation errors |
| IR validator | `src/ir/validator.rs` | Check IR consistency before and after optimization. | IR and semantic result | Validation diagnostics |
| Optimizer | `src/ir/optimizer/` | Apply constant folding, constant propagation, and dead-code elimination until no further changes occur. | Mutable IR | Optimized IR and statistics |
| Bytecode generator | `src/bytecode/generator.rs` | Map IR operations and symbols/temporaries into bytecode instructions and numbered slots. | Optimized IR and semantic result | `BytecodeProgram` and generation errors |
| Bytecode validator | `src/bytecode/validator.rs` | Validate slots, jump targets, operand types, and stack behavior/control-flow joins. | Bytecode program | Validation diagnostics |
| Virtual machine | `src/vm/` | Fetch and execute bytecode using an operand stack and slot storage; collect printed output. | Validated bytecode | Runtime output or runtime error |
| Report support | `src/main.rs` | Create report files and record report-writing errors. | Stage outputs and diagnostics | `.txt` reports |

### 3.2.2 Main data structures

- **`Token`, `TokenKind`, `Literal`:** lexical representation and literal values.
- **`Program`, `Stmt`, `StmtKind`, `Expr`, `ExprKind`:** AST representation. AST nodes retain a `NodeId` and `Span`.
- **`SemanticResult`:** expression types, resolved symbol references, symbol records, scope records, semantic events, and semantic errors.
- **`IrProgram`, `IrInstruction`, `InstructionKind`, `Operand`, `Place`, `TempId`, `LabelId`:** TAC representation and its operands/control-flow labels.
- **`BytecodeProgram`, `BytecodeInstruction`, `Opcode`, `Slot`, `SlotId`, `InstructionIndex`:** executable bytecode and slot mapping.
- **`RuntimeValue`:** runtime values for integer, float, Boolean, and string types.
- **`VirtualMachine`:** instruction pointer, operand stack, variable/temp slot storage, and collected output.

### 3.2.3 Component interaction rules

1. The parser consumes tokens; it does not perform semantic type checking.
2. The semantic analyzer consumes the AST; it does not parse source characters.
3. IR generation requires successful semantic analysis and uses semantic information for types and symbol resolution.
4. IR is validated before optimization and again after optimization.
5. Bytecode generation occurs only after optimized IR is valid.
6. Bytecode is validated before VM execution.
7. The VM executes bytecode and does not need to parse source text.
8. The driver owns orchestration and report-file creation; stage modules own their specific transformations and validation rules.

## 3.3 Tools and Technologies

| Technology | Use | Reason for selection |
|---|---|---|
| Rust | Compiler, bytecode tools, and VM implementation | Provides static typing, explicit data structures, pattern matching, ownership/borrowing, and control over memory representation. These features are useful for a compiler with many structured intermediate forms. |
| Cargo | Build, dependency, and test workflow | Standard Rust project tool; provides repeatable builds and a unified test command. |
| Rust standard library | File I/O, collections, formatting, CLI argument access, process exit codes | The current implementation does not require external crates for its core compiler functionality. |
| Git | Source version control | Supports incremental development, milestone commits, and change tracking. |
| Markdown and Mermaid | Architecture and language documentation | Keeps documentation versionable with the source and allows diagrams to be maintained as text. |
| PowerShell test runner | Executes the 25 sample `.nxs` programs and compares their expected output | Provides a repeatable end-to-end check in the project's Windows development environment. |

No external database, web framework, GUI toolkit, or network middleware is required by the current system.

## 3.4 UML Diagrams

### 3.4.1 Use Case Diagram

The primary actor is the NEXUS programmer. The developer/evaluator is a secondary stakeholder who inspects generated reports and tests compiler behavior.

```mermaid
flowchart LR
    U["NEXUS Programmer"]
    D["Developer / Evaluator"]
    subgraph SYS["NEXUS Compiler System"]
      UC1(("Compile .nxs source"))
      UC2(("View program output"))
      UC3(("Read diagnostics"))
      UC4(("Inspect compiler reports"))
      UC5(("Request help / version"))
    end
    U --- UC1
    U --- UC2
    U --- UC3
    U --- UC5
    D --- UC1
    D --- UC3
    D --- UC4
```

### 3.4.2 Class / Structure Diagram

The implementation uses Rust structs and enums rather than an inheritance-heavy object model. The diagram therefore shows data structures and their relationships, not artificial class inheritance.

```mermaid
classDiagram
    class Scanner {
        -source: Vec~char~
        -start: usize
        -current: usize
        -line: usize
        -column: usize
        +new(source)
        +scan_tokens() ScanResult
    }

    class ScanResult {
        +tokens: Vec~Token~
        +errors: Vec~LexError~
    }

    class Token {
        +kind: TokenKind
        +lexeme: String
        +literal: Option~Literal~
        +line: usize
        +column: usize
    }

    class Parser {
        -tokens: Vec~Token~
        -current: usize
        -errors: Vec~ParseError~
        +new(tokens)
        +parse_program() Program
    }

    class Program {
        +statements: Vec~Stmt~
    }

    class Stmt {
        +id: NodeId
        +span: Span
        +kind: StmtKind
    }

    class Expr {
        +id: NodeId
        +span: Span
        +kind: ExprKind
    }

    class Analyzer {
        +new()
        +analyze(program) SemanticResult
    }

    class SemanticResult {
        +expression_types
        +resolved_symbols
        +declared_symbols
        +symbols
        +scopes
        +events
        +errors
    }

    class SymbolTable {
        +declare()
        +resolve()
        +enter_scope()
        +exit_scope()
    }

    class Symbol
    class Scope

    class IrGenerator {
        +new(semantic)
        +generate_program(program) IrGenerationResult
    }

    class IrGenerationResult {
        +program: IrProgram
        +errors
    }

    class IrProgram {
        +instructions
        +temporary_types
    }

    class IrValidator {
        +validate()
    }

    class Optimizer {
        +optimize(program) OptimizationStats
    }

    class BytecodeGenerator {
        +new()
        +generate(ir, semantic) BytecodeGenerationResult
    }

    class BytecodeProgram {
        +instructions
        +slots
        +variable_slots
        +temporary_slots
    }

    class BytecodeValidator {
        +validate(program)
    }

    class VirtualMachine {
        -instruction_pointer
        -stack
        -slots
        -output
        +new(program)
        +run() Result
        +output()
    }

    class RuntimeValue

    Scanner --> ScanResult : produces
    ScanResult o-- Token

    Parser --> Program : constructs
    Program o-- Stmt
    Stmt --> Expr : contains expressions

    Analyzer --> SemanticResult : produces
    Analyzer --> SymbolTable : uses internally
    SemanticResult o-- Symbol
    SemanticResult o-- Scope

    IrGenerator --> SemanticResult : receives
    IrGenerator --> Program : processes
    IrGenerator --> IrGenerationResult : produces
    IrGenerationResult o-- IrProgram

    IrValidator --> IrProgram : validates
    Optimizer --> IrProgram : optimizes

    BytecodeGenerator --> IrProgram : reads
    BytecodeGenerator --> SemanticResult : reads
    BytecodeGenerator --> BytecodeProgram : produces

    BytecodeValidator --> BytecodeProgram : validates
    VirtualMachine --> BytecodeProgram : executes
    VirtualMachine o-- RuntimeValue : stores
```

### 3.4.3 Sequence Diagram: Successful Compilation and Execution

```mermaid
sequenceDiagram
    actor User
    participant CLI as Compiler Driver
    participant Lexer
    participant Parser
    participant Sem as Semantic Analyzer
    participant IR as IR Generator and Validator
    participant Optimizer
    participant BC as Bytecode Generator and Validator
    participant VM as Virtual Machine

    User->>CLI: nexus run program.nxs
    CLI->>CLI: Read source file
    CLI->>CLI: Create report directory
    CLI->>CLI: Create five report files

    CLI->>Lexer: scan_tokens(source)
    Lexer-->>CLI: Tokens and lexical errors
    CLI->>CLI: Write lexer report

    CLI->>Parser: parse_program(tokens)
    Parser-->>CLI: AST and parser errors
    CLI->>CLI: Write parser report

    alt Lexical or syntax errors exist
        CLI->>CLI: Skip semantic analysis
        CLI-->>User: Diagnostics and reports
    else Front end valid
        CLI->>Sem: analyze(AST)
        Sem-->>CLI: SemanticResult
        CLI->>CLI: Write semantic report

        alt Semantic errors exist
            CLI->>CLI: Skip IR generation
            CLI-->>User: Semantic diagnostics and reports
        else Semantically valid
            CLI->>IR: generate_program(AST)
            Note over IR: Generator uses SemanticResult
            IR-->>CLI: TAC and generation errors

            CLI->>IR: Validate generated TAC
            IR-->>CLI: Validation result

            alt Initial IR invalid
                CLI-->>User: IR diagnostics and reports
            else Initial IR valid
                CLI->>Optimizer: Optimize TAC
                Optimizer-->>CLI: Optimized TAC and statistics

                CLI->>IR: Validate optimized TAC
                IR-->>CLI: Validation result

                alt Optimized IR invalid
                    CLI-->>User: IR validation diagnostics
                else Optimized IR valid
                    CLI->>BC: Generate bytecode
                    BC-->>CLI: BytecodeProgram and errors

                    CLI->>BC: Validate bytecode
                    BC-->>CLI: Validation result

                    alt Bytecode invalid
                        CLI-->>User: Bytecode diagnostics
                    else Bytecode valid
                        CLI->>VM: run(bytecode)
                        VM-->>CLI: Output or RuntimeError

                        CLI->>CLI: Write execution results
                        CLI-->>User: Program output or runtime diagnostic
                    end
                end
            end
        end
    end

    Note over CLI,VM: Reports are stored in the source file sibling report directory
```

### 3.4.4 Component Diagram

```mermaid
flowchart TB
    CLI["CLI and Compiler Driver"]

    subgraph FRONT["Front End"]
        LEX["Lexer"]
        PAR["Parser and AST"]
        SEM["Semantic Analyzer and Symbol Table"]
    end

    subgraph MID["Intermediate Representation"]
        IRG["TAC Generator"]
        IRV1["Initial IR Validator"]
        OPT["Optimization Passes"]
        IRV2["Optimized IR Validator"]
    end

    subgraph BACK["Back End and Runtime"]
        BCG["Bytecode Generator"]
        BCV["Bytecode Validator"]
        VM["Stack-Based Virtual Machine"]
    end

    REP["Five Compiler Report Files"]
    OUT["Program Output / Runtime Diagnostics"]

    CLI --> LEX
    LEX --> PAR
    PAR --> SEM
    SEM --> IRG
    IRG --> IRV1
    IRV1 --> OPT
    OPT --> IRV2
    IRV2 --> BCG
    BCG --> BCV
    BCV --> VM
    VM --> OUT

    CLI -.-> REP
    LEX -.-> REP
    PAR -.-> REP
    SEM -.-> REP
    IRG -.-> REP
    OPT -.-> REP
    BCG -.-> REP
    BCV -.-> REP
    VM -.-> REP
```

## 3.5 Deployment Architecture

NEXUS is deployed as a local command-line application. Its compiler stages and virtual machine execute within one process on the user's machine. The system does not require a remote server, database, network service, or separate runtime installation.

The project supports three ways to obtain the executable:

1. **Build from source:** Cargo compiles the Rust project and produces the executable.
2. **Cargo installation:** `cargo install --path . --locked` installs the executable into Cargo's configured binary directory.
3. **Standalone Windows distribution:** A release executable is distributed with the Windows installer scripts. The installer copies the executable into the current user's local programs directory and adds that directory to the user's PATH.

### 3.5.1 Deployment Environment

| Deployment element | Description |
|---|---|
| Target application | NEXUS compiler executable (`nexus.exe` on Windows). |
| Operating environment | Local user machine running a supported operating system. |
| Windows installation directory | `%LOCALAPPDATA%\Programs\NEXUS`. |
| Command discovery | The installation directory is added to the current user's `PATH`. |
| Installer | `install.bat` launches `install.ps1`. |
| Input | A NEXUS source file with the `.nxs` extension. |
| Output | Program output, compiler diagnostics, and five text reports. |
| Runtime | Custom NEXUS virtual machine executing generated bytecode in memory. |

The standalone Windows installer does not require administrator privileges because it installs into the current user's application directory and modifies the user's PATH rather than the system PATH.

### 3.5.2 Deployment Diagram

```mermaid
flowchart TB

    subgraph DEV["Developer / Build Machine"]
        SRC["NEXUS Rust Source Code"]
        CARGO["Cargo Release Build"]
        RELEASE["target/release/nexus.exe"]

        SRC --> CARGO
        CARGO --> RELEASE
    end

    subgraph DIST["Windows Distribution Package"]
        ZIP["NEXUS-0.1.0-windows-x64.zip"]
        PACKAGE_EXE["nexus.exe"]
        BAT["install.bat"]
        PS["install.ps1"]

        ZIP --> PACKAGE_EXE
        ZIP --> BAT
        ZIP --> PS
    end

    RELEASE --> ZIP

    subgraph USER["End User's Windows Machine"]

        subgraph INSTALL["Installation Process"]
            RUN_BAT["User runs install.bat"]
            RUN_PS["PowerShell installer"]
            DEST["%LOCALAPPDATA%\\Programs\\NEXUS\\nexus.exe"]
            PATH["User PATH environment variable"]

            RUN_BAT --> RUN_PS
            RUN_PS -->|"Copies executable"| DEST
            RUN_PS -->|"Adds installation directory"| PATH
        end

        subgraph EXEC["Program Execution"]
            TERMINAL["PowerShell / Command Prompt"]
            CLI["NEXUS CLI Process"]
            SOURCE["User's .nxs Source File"]
            PIPE["Compiler Pipeline and Virtual Machine"]
            OUTPUT["Program Output / Diagnostics"]

            TERMINAL -->|"nexus run program.nxs"| CLI
            SOURCE --> CLI
            CLI --> PIPE
            PIPE --> OUTPUT
        end

        subgraph REPORT["Compiler Reports"]
            REPORT_DIR["program_reports/"]
            LEX["program_lexer.txt"]
            PAR["program_parser.txt"]
            SEM["program_semantic.txt"]
            IR["program_ir.txt"]
            BC["program_bytecode.txt"]

            REPORT_DIR --> LEX
            REPORT_DIR --> PAR
            REPORT_DIR --> SEM
            REPORT_DIR --> IR
            REPORT_DIR --> BC
        end

        PATH -.->|"Command lookup"| CLI
        DEST -.->|"Installed executable"| CLI
        PIPE -->|"Writes reports beside source file"| REPORT_DIR
    end

    PACKAGE_EXE -->|"Extracted by user"| RUN_BAT
    BAT --> RUN_PS
```

### 3.5.3 Installation Sequence

The Windows standalone installation follows this sequence:

1. The user extracts the distribution package.
2. The user launches `install.bat`.
3. The batch file invokes `install.ps1`.
4. The PowerShell script locates the distributed `nexus.exe`.
5. The executable is copied into `%LOCALAPPDATA%\Programs\NEXUS`.
6. The installation directory is added to the current user's PATH while preserving existing PATH entries.
7. The installer verifies the installed executable by requesting its version.
8. The user opens a new terminal and can invoke `nexus` from the command line.

### 3.5.4 Runtime Deployment Sequence

After installation, the user invokes NEXUS with a source-file path:

```powershell
nexus run program.nxs
```

The operating system locates `nexus.exe` through PATH and starts the compiler process. NEXUS reads the source file, executes the compilation pipeline, validates the generated bytecode, and runs it using the virtual machine.

The compiler writes its diagnostic reports in a new diectory that is alongside the input source file. Program output and diagnostics are presented through the command-line interface.

### 3.5.5 Deployment Characteristics

- **Local execution:** Compilation and execution take place on the user's machine.
- **Single-process deployment:** Compiler stages and the VM execute within one application process.
- **No server dependency:** The compiler does not require a network connection or remote service to compile and execute programs.
- **User-level installation:** The Windows installer installs without requiring administrator privileges.
- **Command-line accessibility:** PATH configuration allows the executable to be invoked from different working directories.
- **Source-file-based workflow:** Users provide `.nxs` files as command-line arguments.
- **Diagnostic artifacts:** Reports are generated as text files in a new directory.

The deployment architecture is intentionally simple because NEXUS is a standalone compiler and runtime rather than a distributed application.
---

# 4. Software Design

## 4.1 Design Principles

The design follows the SOLID principles introduced in Chapter 5 of the course. Because NEXUS is written in Rust and uses structs, enums, modules, and functions rather than a class hierarchy, SOLID is evaluated at the level of modules, types, and responsibilities. The report distinguishes principles that are already reflected in the code from those that are only partially supported.

### 4.1.1 Single Responsibility Principle (SRP)

**Principle:** A module or unit should have one primary reason to change.

**Application in NEXUS:** The scanner recognizes tokens; the parser builds syntax trees; the semantic analyzer checks meaning; optimizer modules perform individual transformations; validators check IR/bytecode invariants; and the VM executes bytecode. For example, `constant_folding.rs`, `constant_propagation.rs`, and `dead_code_elimination.rs` are separate modules.

**Why it is used:** Compiler stages evolve for different reasons. A change to string escape rules should not require changes to VM instruction execution. A new optimization should not require rewriting lexical analysis. Separating responsibilities limits the scope of changes and makes tests more focused.

**Benefit:** Higher cohesion, clearer ownership, easier debugging, and more localized tests.

**Trade-off:** More modules and explicit data structures are required. The compiler driver still coordinates multiple responsibilities, including stage order and report generation; it is an orchestration component and may be further decomposed if it grows.

### 4.1.2 Open–Closed Principle (OCP)

**Principle:** Software entities should be open for extension but closed for modification.

**Application in NEXUS:** The optimizer has independently callable passes and a central optimization loop. This makes it possible to add another pass as a separate function and integrate it into the optimizer. Structured enums also make supported operations explicit.

**Why it is used:** Compiler features and optimization techniques are likely to grow. Independent passes reduce the amount of existing logic that must be changed when an optimization is added.

**Current limitation:** Rust enums such as `Opcode`, `InstructionKind`, `ExprKind`, and `StmtKind` are closed sets. Adding a new variant can require updating several exhaustive `match` expressions. Therefore NEXUS follows OCP in some module boundaries but does not claim complete OCP compliance.

### 4.1.3 Liskov Substitution Principle (LSP)

**Principle:** An instance of a subtype should be usable wherever its base type is expected without changing the correctness of the program.

**Application in NEXUS:** The current implementation has no substantial inheritance hierarchy or user-defined subtype family. Rust enums represent alternatives directly, so LSP is not a major design mechanism in the current architecture.

**Why this is acceptable:** Introducing inheritance solely to demonstrate LSP would add complexity without solving a current compiler problem. If future compiler backends or interchangeable execution engines introduce trait-based implementations, substitutability contracts should be tested.

### 4.1.4 Interface Segregation Principle (ISP)

**Principle:** A client should not be forced to depend on methods it does not use.

**Application in NEXUS:** Modules expose stage-specific APIs. The VM accepts a `BytecodeProgram`; it does not depend on lexer or parser operations. The optimizer accepts an `IrProgram`; it does not need the scanner's internal state. This is a module-level form of narrow interface design.

**Why it is used:** Narrow interfaces reduce unnecessary coupling and make components easier to test independently.

**Current limitation:** Some public data structures expose fields directly, so the design does not enforce every invariant through private interfaces. Encapsulation can be strengthened as the project grows.

### 4.1.5 Dependency Inversion Principle (DIP)

**Principle:** High-level policy should not depend directly on low-level implementation details; both should depend on abstractions.

**Application in NEXUS:** Stage boundaries rely on structured data types (`Program`, `SemanticResult`, `IrProgram`, and `BytecodeProgram`) rather than sharing scanner/parser internal state. However, `main.rs` currently constructs and calls concrete stage types directly.

**Why it is partially used:** Stable intermediate representations provide a degree of abstraction between compiler stages. This is sufficient for the current small, single-backend system.

**Improvement opportunity:** If multiple backends, report sinks, or runtime engines are added, Rust traits can define explicit stage interfaces so the driver depends on abstractions rather than concrete implementations.

### 4.1.6 SOLID assessment

| Principle | Current assessment | Evidence / limitation |
|---|---|---|
| SRP | Strongly applied | Separate lexer, parser, semantic, IR, optimizer, validator, bytecode, and VM modules. |
| OCP | Partially applied | Independent optimizer passes and stage interfaces help extension; enum variants still require exhaustive-match updates. |
| LSP | Not a central mechanism | No meaningful inheritance hierarchy exists in the current Rust design. |
| ISP | Partially applied | Stage-specific APIs limit dependencies, though some structures expose fields directly. |
| DIP | Partially applied | Intermediate data contracts separate stages, but the driver directly constructs concrete components. |

## 4.2 Design Patterns

### 4.2.1 Selected pattern: Interpreter (instruction-interpreter adaptation)

**Course classification:** GoF behavioral design pattern (Chapter 4 catalog).

**Problem.** Once bytecode has been generated, NEXUS needs a runtime mechanism that understands each instruction and performs the corresponding operation. The VM must process a sequence of operations while maintaining execution state, variable storage, and an operand stack.

**Solution in NEXUS.** `Opcode` represents the operations understood by the VM. `BytecodeInstruction` packages an opcode with its `BytecodeSource` metadata. `VirtualMachine::run` advances the instruction pointer and delegates each instruction to the instruction-execution logic, which matches the opcode and applies its behavior to the VM state. The bytecode sequence is therefore a small instruction language interpreted by the runtime.

**Why this pattern was chosen.**

1. The VM must interpret a finite, explicit instruction set rather than execute native machine code.
2. An enum-based instruction representation is idiomatic in Rust and makes the supported operations explicit.
3. Centralized instruction dispatch keeps the execution semantics in the VM rather than scattering runtime behavior across compiler stages.
4. The bytecode representation is independent of the original source syntax, allowing the VM to execute generated instructions without reparsing the source.
5. Source metadata attached to instructions supports runtime diagnostics that can refer back to the source program.

**Benefits.** Clear instruction semantics, straightforward dispatch, explicit supported operations, and a natural boundary between code generation and execution.

**Trade-offs and adaptation.** This is an instruction-interpreter adaptation of the GoF Interpreter idea, not a literal class-per-grammar-production implementation. The VM's `match` dispatch is simple and efficient for a small opcode set, but adding an opcode requires updating the VM execution logic and relevant validation/type rules. If the instruction set becomes large or dynamically extensible, a different dispatch organization may be considered.

### 4.2.2 Patterns considered but not claimed as implemented

| GoF pattern from the course | Decision | Reason |
|---|---|---|
| Factory Method | Not used as a formal pattern | The current stages and runtime values are constructed directly with Rust constructors and enum variants. There is no creator hierarchy that defers selection of a product subtype. A `new` or conversion function alone is not enough to claim Factory Method. |
| Adapter | Not currently required | The compiler does not currently integrate an external component whose interface conflicts with a NEXUS interface. If an external assembler, debugger, or backend is added, an adapter may become useful. |
| Observer | Not implemented | Semantic events are appended to a vector and later written to a report. No subject maintains observer registrations or automatically notifies subscribers. |
| Memento | Not required | The compiler does not need to snapshot and restore an object's internal state for undo/redo or rollback. |
| Strategy | Not currently formalized | Optimization passes are separate functions, but the optimizer selects and runs a fixed sequence. They are not currently interchangeable runtime strategy objects behind a common interface. |
| Command | Not claimed | Bytecode instructions describe operations, but execution is handled by a central VM dispatcher rather than by separate command objects with their own execution methods. |

The selected Interpreter adaptation addresses an actual runtime responsibility. Other GoF patterns are not added merely to increase the pattern count; they should be introduced only when their underlying problem exists.

---

# 5. Low-Level Design

This section describes how the principal components work internally. The pseudocode is language-neutral but follows the actual control flow and data responsibilities in the Rust implementation.

## 5.1 Overall Compilation Algorithm

```text
ALGORITHM Compile(source_path)
    validate command-line arguments
    require source_path extension to be .nxs
    source ← read source_path
    create lexer, parser, semantic, IR, and bytecode report files

    scan_result ← Lexer(source).scan_tokens()
    write tokens and lexical diagnostics to lexer report

    parser ← Parser(scan_result.tokens)
    ast ← parser.parse_program()
    write AST and syntax diagnostics to parser report

    IF scan_result has lexical errors OR parser has syntax errors THEN
        mark compilation as failed
        write that semantic analysis and later stages were skipped
        write skipped-stage information to reports
        RETURN failure
    END IF

    semantic_result ← Analyzer().analyze(ast)
    write symbols, scopes, expression types, resolved references,
          events, and semantic errors to semantic report

    IF semantic_result has errors THEN
        mark compilation as failed
        skip IR generation and later stages
        RETURN failure
    END IF

    ir_result ← IrGenerator(semantic_result).generate_program(ast)
    IF IR generation reports errors THEN
        RETURN failure
    END IF

    IF IrValidator(ir_result.program, semantic_result) reports errors THEN
        RETURN failure
    END IF

    optimization_stats ← optimize(ir_result.program)
    IF IrValidator(optimized IR, semantic_result) reports errors THEN
        RETURN failure
    END IF

    bytecode_result ← BytecodeGenerator().generate(optimized IR, semantic_result)
    IF bytecode generation reports errors THEN
        RETURN failure
    END IF

    IF BytecodeValidator(bytecode_result.program) reports errors THEN
        RETURN failure
    END IF

    vm ← VirtualMachine(bytecode_result.program)
    execution_result ← vm.run()
    IF execution_result is successful THEN
        display and report vm.output()
    ELSE
        report runtime error with instruction/source context
        RETURN failure
    END IF

    finalize report files
    RETURN process exit status
END ALGORITHM
```

The driver does not allow semantic analysis to proceed after lexical or syntax errors, does not allow IR generation after semantic errors, and does not execute bytecode that fails validation.

## 5.2 Lexical Analysis

**Implementation:** `src/lexer/scanner.rs`, `token.rs`, and `error.rs`.

### 5.2.1 Internal state

The scanner stores the source as characters and tracks the beginning/current positions of the token being scanned. It also tracks the current line and column and the token-start line and column. This state allows it to preserve the original lexeme and attach source coordinates to tokens and errors.

### 5.2.2 Scanning algorithm

```text
ALGORITHM ScanTokens(source)
    initialize scanner position and empty token/error collections

    WHILE source is not exhausted
        mark current position as start of next token
        token_result ← ScanOneToken()

        IF token_result is a token THEN
            append token to token collection
        ELSE IF token_result is a recoverable lexical error THEN
            append error to error collection
            continue from scanner's recovery position
        END IF
    END WHILE

    append EOF token
    RETURN ScanResult(tokens, errors)
END ALGORITHM
```

### 5.2.3 Token recognition

The scanner distinguishes identifiers/keywords, numeric literals, strings, operators, punctuation, whitespace, and comments. Numeric scanning validates the numeric form and supported range. String scanning supports the implemented escape sequences and reports invalid escapes or unterminated strings. Comment scanning ignores `//` comments and `/* ... */` comments, reporting an unterminated block comment.

### 5.2.4 Error recovery

The scanner records the location of a lexical problem and attempts to advance to a safe scanning position. Recovery is context-sensitive for strings so that escaped quote characters are not mistaken for the end of a string. The goal is to report multiple independent lexical errors in one run when the remaining source can still be scanned.

## 5.3 Syntax Analysis and AST Construction

**Implementation:** `src/parser/parser.rs`, `ast.rs`, and `error.rs`.

### 5.3.1 Parsing technique

The parser is a handwritten recursive-descent parser. It uses a current token index and helper operations such as `peek`, `advance`, `check`, `matches`, and `consume`. Statement forms are dispatched according to the next token. Expressions are parsed through precedence-specific functions and a shared binary-level parser.

### 5.3.2 Expression precedence

From highest to lowest, the implemented expression levels are:

1. Primary expressions and grouping.
2. Unary operations and prefix/postfix increment/decrement.
3. Multiplication, division, and modulo.
4. Addition and subtraction.
5. Comparisons.
6. Equality and inequality.
7. Logical AND.
8. Logical OR.

Operators within the binary precedence levels are parsed left-associatively. Unary operators are parsed recursively, giving right-associative unary behavior.

### 5.3.3 AST construction algorithm

```text
ALGORITHM ParseProgram(tokens)
    ensure token sequence ends with EOF
    statements ← empty list

    WHILE current token is not EOF
        start_position ← current token index
        statement ← ParseStatement()

        IF statement exists THEN
            append statement to statements
        ELSE
            Synchronize(start_position)
        END IF
    END WHILE

    RETURN Program(statements)
END ALGORITHM
```

The AST uses `StmtKind` and `ExprKind` enums. Each statement and expression includes a node identifier and source span. The AST is a structural representation; it does not evaluate expressions.

### 5.3.4 Statement-level synchronization

When a statement cannot be parsed, the parser records a `ParseError` with expected/found token details. It then advances to a likely statement boundary or a recognized statement-start token. A closing brace is preserved for the enclosing block parser. This allows later valid statements to remain parseable after a malformed statement.

## 5.4 Semantic Analysis and Symbol Table

**Implementation:** `src/semantic/analyzer.rs`, `types.rs`, `scope.rs`, `symbol_table.rs`, `events.rs`, and `error.rs`.

### 5.4.1 Symbol and scope model

A symbol records its ID, name, semantic type, declaring scope ID, and declaration span. A scope records its ID, optional parent, child scopes, and mapping from names to symbol IDs. The symbol table maintains the active scope.

### 5.4.2 Identifier resolution

```text
ALGORITHM Resolve(name, current_scope)
    scope ← current_scope

    WHILE scope exists
        IF scope contains name THEN
            RETURN symbol referenced by scope[name]
        END IF
        scope ← parent(scope)
    END WHILE

    RETURN NOT_FOUND
END ALGORITHM
```

The nearest declaration wins. This supports lexical scope and shadowing. A declaration with the same name in the same scope is rejected.

### 5.4.3 Declaration checking

```text
ALGORITHM AnalyzeDeclaration(name, declared_type, initializer)
    initializer_type ← InferType(initializer)

    IF initializer_type exists AND initializer_type ≠ declared_type THEN
        report type mismatch
    END IF

    attempt to declare name with declared_type in current scope
    IF declaration already exists in current scope THEN
        report duplicate declaration
    END IF
END ALGORITHM
```

The initializer is analyzed before the new declaration is inserted. This means an outer declaration can be referenced in an inner declaration's initializer. If the initializer has an invalid type, the declared name is still registered using its declared type, reducing cascading undeclared-name diagnostics.

### 5.4.4 Block analysis

```text
ALGORITHM AnalyzeBlock(statements)
    enter new scope
    record ScopeEntered event

    FOR EACH statement IN statements
        AnalyzeStatement(statement)
    END FOR

    record ScopeExited event
    exit current scope
END ALGORITHM
```

### 5.4.5 Expression type inference

The analyzer recursively determines expression types. Literal nodes have the type corresponding to their literal variant. Identifier nodes resolve through the symbol table. Unary and binary nodes are checked against the operator compatibility rules. Both operands of a binary expression are analyzed independently so multiple errors can be reported. `if` and `while` conditions must have type `bool`.

The semantic result stores expression types and resolved symbol IDs separately from the AST. This keeps source structure distinct from facts discovered by semantic analysis.

## 5.5 Intermediate Representation Generation

**Implementation:** `src/ir/generator.rs`, `instruction.rs`, `operand.rs`, `program.rs`, and `formatter.rs`.

### 5.5.1 IR representation

The TAC instruction model includes:

- `Move`: assign an operand to a variable or temporary place.
- `Unary`: compute a unary result into a temporary.
- `Binary`: compute a binary result into a temporary.
- `Print`: emit a value for output.
- `Label`: mark a control-flow location.
- `Jump`: unconditional control transfer.
- `JumpIfFalse`: conditional control transfer.

Operands represent constants or temporaries; destinations distinguish variable places from temporary places. Instructions retain source metadata (`NodeId` and source span).

### 5.5.2 Expression lowering

```text
ALGORITHM LowerExpression(expression)
    CASE expression.kind OF
        Literal(value):
            RETURN Constant(value)

        Identifier(name):
            symbol ← semantic_result.resolved_symbol(expression.id)
            RETURN VariablePlace(symbol)

        Unary(operator, operand):
            operand_value ← LowerExpression(operand)
            result_temp ← NewTemporary()
            emit Unary(result_temp, operator, operand_value)
            RETURN Temporary(result_temp)

        Binary(left, operator, right):
            left_value ← LowerExpression(left)
            right_value ← LowerExpression(right)
            result_temp ← NewTemporary()
            emit Binary(result_temp, left_value, operator, right_value)
            RETURN Temporary(result_temp)

        Increment(name, operator, prefix_or_postfix):
            lower using the variable's resolved symbol and preserve
            the prefix/postfix expression result semantics

        Grouping(inner):
            RETURN LowerExpression(inner)
    END CASE
END ALGORITHM
```

### 5.5.3 Control-flow lowering

Conditionals and loops are represented with labels and jumps. An `if` condition branches to the alternative path when false; the then branch jumps over the else branch when necessary. A `while` loop has a condition label, a conditional exit jump, a body, and a backward jump to the condition label.

## 5.6 IR Validation

**Implementation:** `src/ir/validator.rs`.

The IR validator checks that the generated intermediate program is consistent with semantic information and the IR's own structural rules. The driver validates the original IR and validates it again after optimization. This second validation is important because optimizations transform instructions and must not silently introduce an invalid representation.

## 5.7 Optimization

**Implementation:** `src/ir/optimizer/`.

The optimizer currently runs three passes repeatedly until no pass reports a change:

1. Constant folding.
2. Constant propagation.
3. Dead-code elimination.

```text
ALGORITHM Optimize(ir)
    initialize total optimization statistics

    REPEAT
        folded ← FoldConstants(ir)
        propagated ← PropagateConstants(ir)
        removed ← EliminateDeadCode(ir)

        add each pass count to total statistics
    UNTIL folded = 0 AND propagated = 0 AND removed = 0

    RETURN total statistics
END ALGORITHM
```

### 5.7.1 Constant folding

Constant folding evaluates operations whose operands are compile-time literals and replaces the operation with the resulting literal move where safe. Integer operations use checked arithmetic. Floating-point results are accepted only when finite. Operations that cannot safely be evaluated, such as division by zero or overflow, are not folded.

### 5.7.2 Constant propagation

Constant propagation tracks known temporary values within the current basic block and replaces uses of known temporaries with constants. The tracked values are cleared at labels and control-flow jumps so assumptions are not incorrectly carried across branch boundaries.

### 5.7.3 Dead-code elimination

Dead-code elimination counts temporary uses and removes instructions whose temporary result is never used. It repeats because removing one dead instruction can make its input calculations dead as well. Observable operations such as `Print`, variable assignments, labels, and jumps are preserved by the pass's rules.

## 5.8 Bytecode Generation and Slot Allocation

**Implementation:** `src/bytecode/generator.rs`, `instruction.rs`, `program.rs`, and `error.rs`.

### 5.8.1 Bytecode model

The bytecode instruction set includes operations for:

- Pushing constants.
- Loading a slot onto the operand stack.
- Storing a stack value into a slot.
- Unary operations.
- Binary operations.
- Printing values.
- Unconditional jumps.
- Conditional jumps when a Boolean condition is false.

`BytecodeInstruction` stores an `Opcode` and `BytecodeSource`. The source metadata connects the instruction to the originating IR instruction, AST node, and source span.

### 5.8.2 Slot model

`BytecodeProgram` contains instructions and slot metadata. Slots are numbered with `SlotId` and identify the kind of stored value. The program supports lookup from semantic symbol IDs and IR temporary IDs to bytecode slots. Variable slots and temporary slots are distinguishable.

### 5.8.3 Generation algorithm

```text
ALGORITHM GenerateBytecode(optimized_ir, semantic_result)
    allocate bytecode slots for required symbols and temporaries
    initialize instruction list and label-to-instruction mapping

    FOR EACH IR instruction IN optimized_ir
        translate the IR operation into one or more stack-machine opcodes
        translate IR labels into bytecode instruction positions
        preserve originating source metadata
    END FOR

    resolve symbolic IR jumps to bytecode instruction indices
    construct BytecodeProgram(instructions, slots, mappings)
    RETURN program and generation diagnostics
END ALGORITHM
```

## 5.9 Bytecode Validation

**Implementation:** `src/bytecode/validator.rs` and `validation_error.rs`.

The bytecode validator performs several complementary checks:

- Slot IDs and symbol/temporary-to-slot mappings are valid and consistent.
- Every slot referenced by an instruction exists.
- Jump and conditional-jump targets are within the valid instruction range (including the permitted terminal position).
- Instruction operand types are compatible with the opcode's declared types.
- Stack operations do not underflow.
- Stack types are consistent at control-flow joins and loop boundaries.
- The terminal program state satisfies the expected stack condition.

The validator is a safety boundary between code generation and execution. A bytecode program with validation errors is not passed to the VM by the compiler driver.

## 5.10 Virtual Machine

**Implementation:** `src/vm/machine.rs`, `value.rs`, and `error.rs`.

### 5.10.1 Runtime state

The VM maintains:

- An instruction pointer identifying the next bytecode instruction.
- An operand stack used by arithmetic, logical, comparison, load/store, and print operations.
- Numbered slots for variable and temporary storage.
- A collection of output lines produced by print instructions.

`RuntimeValue` represents the four NEXUS runtime types. The VM receives a `BytecodeProgram` and does not need the original source text to execute it. Source metadata on bytecode instructions is used to associate runtime failures with the originating source location.

### 5.10.2 Execution loop

```text
ALGORITHM RunVirtualMachine(program)
    instruction_pointer ← 0
    initialize empty operand stack
    initialize slots using program slot metadata
    initialize empty output collection

    WHILE instruction_pointer < number of instructions
        instruction ← program.instructions[instruction_pointer]
        execute instruction according to its opcode

        IF instruction is an unconditional jump THEN
            instruction_pointer ← target
        ELSE IF instruction is a conditional jump THEN
            pop Boolean condition
            IF condition is false THEN
                instruction_pointer ← target
            ELSE
                instruction_pointer ← instruction_pointer + 1
            END IF
        ELSE
            instruction_pointer ← instruction_pointer + 1
        END IF

        IF execution fails THEN
            RETURN RuntimeError with instruction/source metadata
        END IF
    END WHILE

    RETURN success and collected output
END ALGORITHM
```

### 5.10.3 Stack operation examples

For an arithmetic operation such as `a + b`, bytecode generation emits instructions that load the operands, apply the binary operation, and store or consume the result as required by the IR translation. The VM pops operands in the defined order, checks their runtime forms, applies the operation, and pushes the result.

For a variable read, `LoadSlot(slot)` pushes the value stored in the slot. For a write, `StoreSlot(slot)` pops a value and stores it in the slot. `Print` consumes the top value, converts it to display text, and appends it to the VM output collection.

## 5.11 Report Generation

The compiler driver creates five reports insidea dedicated sibling directory named `<source-name>_reports`:

| Report | Contents |
|---|---|
| `<stem>_lexer.txt` | Tokens, lexical diagnostics, and lexical summary. |
| `<stem>_parser.txt` | AST, parser diagnostics, and parsing summary. |
| `<stem>_semantic.txt` | Symbols, scopes, expression types, resolved references, semantic events, and semantic diagnostics. |
| `<stem>_ir.txt` | Generated TAC, IR-generation diagnostics, validation results, optimization statistics, and optimized IR. |
| `<stem>_bytecode.txt` | Generated slots, bytecode instructions, validation results, VM execution status, output, and runtime diagnostics. |

example:
```
project/
├── program.nxs
└── program_reports/
    ├── program_lexer.txt
    ├── program_parser.txt
    ├── program_semantic.txt
    ├── program_ir.txt
    └── program_bytecode.txt
```
Report-writing failures are recorded by the driver's report status helper. The bytecode is executed in memory; the text bytecode report is for inspection and is not a serialized executable bytecode file.

---

# 6. Quality Attribute Analysis and Architectural Trade-offs

Chapter 2 of the course treats tactics as design decisions used to achieve quality attributes. The tactics below are selected because they address NEXUS's requirements. The table distinguishes tactics already reflected in the implementation from improvements that remain recommendations.

## 6.1 Modifiability

**Goal:** Reduce the effort and side effects of changing the compiler.

| Tactic / design decision | Application in NEXUS | Why selected | Status |
|---|---|---|---|
| Increase semantic coherence / cohesion | Group lexer logic in `lexer`, scope and type logic in `semantic`, and VM execution in `vm`. | Related responsibilities change together; unrelated responsibilities should not be mixed. | Implemented in module organization. |
| Encapsulation | Scanner cursor state, parser cursor state, and VM execution state are held inside their owning components. | Prevents callers from depending on internal algorithms and makes invariants easier to maintain. | Implemented in important components; some data fields remain public. |
| Restrict dependencies | Pass tokens, AST, semantic results, IR, and bytecode through explicit stage boundaries. | A component should depend on the representation it needs, not on every earlier stage's internal state. | Largely implemented. |
| Separate concerns into independent modules | Optimizer passes, validators, and compiler stages are separate source modules. | A new pass or rule can be developed and tested with a smaller change surface. | Implemented. |

**Trade-off:** More explicit structures and interfaces can add code and conversion overhead. This is accepted because clarity and maintainability are more important than minimizing source-file count in this educational compiler.

## 6.2 Testability

**Goal:** Make faults easier to reveal through controlled inputs and observable outputs.

| Tactic | Application in NEXUS | Why selected | Status |
|---|---|---|---|
| Control component inputs | Stage APIs accept explicit source text, token vectors, ASTs, IR programs, or bytecode programs. | Unit tests can construct focused inputs without running the entire CLI. | Implemented. |
| Observe component outputs | Stages return structured results and errors; VM exposes collected output; optimizer returns statistics. | Tests can assert behavior without parsing terminal messages. | Implemented. |
| Limit design complexity | Stage separation and small optimizer passes keep algorithms focused. | Smaller units are easier to reason about and cover with tests. | Implemented as design approach. |
| Validate at boundaries | IR and bytecode are checked before execution and after relevant transformations. | Detects invalid intermediate states close to the component that produced them. | Implemented. |

## 6.3 Performance

**Goal:** Keep compilation and execution work appropriate for the intended small language.

| Tactic / decision | Application in NEXUS | Why selected | Status / trade-off |
|---|---|---|---|
| Reduce unnecessary work through optimization | Constant folding, constant propagation, and dead-code elimination simplify TAC before bytecode generation. | Fewer computations and unused temporaries can reduce runtime work. | Implemented. Optimization itself consumes compile time. |
| Use compact intermediate representations | Enums and vectors represent tokens, AST nodes, IR instructions, bytecode instructions, and runtime values. | Structured, contiguous collections are suitable for sequential compiler processing. | Implemented. |
| Avoid repeated source parsing | Each stage consumes the preceding structured result rather than reparsing the source. | Prevents duplicate work and keeps stage contracts explicit. | Implemented. |
| Consider resource demand | The compiler uses in-memory structures and has no database or service infrastructure. | Appropriate for a small local compiler; avoids unnecessary external resource overhead. | Implemented architectural choice. |

**Trade-off:** The optimizer repeats passes until a fixed point. This improves opportunities for chained simplification but can increase compile time for larger IR programs. The current language and sample programs are small; profiling would be needed before choosing more complex optimization strategies.

## 6.4 Reliability and Correctness

| Tactic / decision | Application in NEXUS | Why selected | Status |
|---|---|---|---|
| Detect faults through validation | IR and bytecode validators check structural, typing, slot, jump, and stack invariants. | Invalid intermediate instructions should be detected before they can cause incorrect execution. | Implemented. |
| Bound error propagation | Later stages are skipped when earlier required stages fail. | Prevents invalid tokens/AST/semantic state from being treated as valid downstream input. | Implemented in the driver. |
| Preserve diagnostic context | AST nodes, IR instructions, and bytecode instructions retain IDs/spans/source references. | Makes failures traceable to source code. | Implemented. |
| Recover from local input errors | Lexer and parser collect multiple errors and attempt recovery. | One malformed construct should not always prevent diagnostics for the rest of the file. | Implemented where recovery is possible. |

NEXUS is a local compiler, so high-availability tactics such as redundant servers, heartbeat monitoring, and replicated services are not justified by its current deployment model.

## 6.5 Usability

- The CLI provides usage, help, and version information.
- Diagnostics include line and column information where available.
- Reports are named from the source file stem, making them easy to locate.
- Runtime output is separated from compiler status messages by a clear output heading.

These decisions are selected because the primary user interaction is command-line compilation and inspection of results. A graphical editor or interactive debugging UI is outside the current scope.

## 6.6 Tactics Not Selected

- **Broker/intermediary for service discovery:** not applicable because the compiler has no distributed services.
- **Maintain multiple copies / replication:** not justified for a local executable and would add complexity without a meaningful availability requirement.
- **Ping/Echo or heartbeat monitoring:** not applicable to the current in-process architecture.
- **Authentication and authorization:** the compiler currently operates on local source files and has no multi-user service boundary. Operating-system file permissions remain the deployment environment's responsibility.
- **Scheduling policy for parallel filters:** compiler stages are dependent and currently execute sequentially; parallel scheduling would not improve the critical path without independent work.

---

# 7. Testing and Verification Strategy

Testing is organized at multiple levels so that both individual transformations and the complete compiler pipeline are verified.

## 7.1 Unit Testing

Unit tests are located with the relevant Rust modules and cover:

- Lexer token recognition, comments, numeric/string literals, escape handling, malformed input, error positions, and recovery.
- Parser statement/expression parsing, precedence, AST construction, syntax diagnostics, and recovery.
- Semantic type inference, declarations, assignments, scope rules, shadowing, and error collection.
- IR generation and validation, including source metadata and control-flow labels.
- Optimizer behavior for constant folding, propagation boundaries, and dead-code elimination.
- Bytecode generation and validation for slot mappings, jump targets, stack underflow, operand types, and branch joins.
- VM arithmetic, logic, comparisons, slots, jumps, printing, and runtime failures.

## 7.2 End-to-End Testing

The project includes 25 NEXUS practice programs and a PowerShell runner that builds the compiler, executes each source file, extracts the program-output section, and compares it with its expected output.

The most recent user-reported run produced **24 passing programs and 1 output mismatch**. The remaining mismatch is a floating-point display difference (`65.30000000000001` versus `65.3`) in the temperature-converter example. It is treated as a formatting/representation difference for this test set, not as evidence that the other 24 programs failed.

## 7.3 Validation Strategy

The compiler uses layered validation checkpoints:

1. Lexer diagnostics before syntax-dependent processing.
2. Parser diagnostics before semantic analysis.
3. Semantic validation before IR generation.
4. Initial IR validation before optimization.
5. Optimized IR validation after optimization.
6. Bytecode validation before VM execution.
7. Runtime checks during instruction execution.

This sequence reduces the chance that an invalid representation will reach a later stage and makes the source of a failure easier to identify.

---

# 8. Limitations and Future Improvements

## 8.1 Current Limitations

- The language has a deliberately limited set of data types and statements.
- General functions, arrays, user-defined types, modules, and interactive input are not implemented.
- There is no native machine-code backend; execution uses the custom bytecode VM.
- Bytecode is passed to the VM in memory. The current text report is not a persistent binary bytecode format.
- The CLI driver coordinates all stages directly; a dedicated compiler-session abstraction could make orchestration easier to extend.
- Some Rust data structures expose fields publicly; stronger encapsulation could protect invariants as the codebase expands.
- The optimizer currently has three passes and uses a repeated fixed-point loop. More advanced control-flow analysis and additional optimizations are future work.
- Floating-point display can expose binary representation precision artifacts.

## 8.2 Future Improvements

1. Add a compiler context/session structure to encapsulate one compilation's source, intermediate results, diagnostics, and report paths.
2. Introduce explicit traits for stage interfaces if multiple implementations or backends become necessary.
3. Add more optimizer passes only when supported by correctness tests and measurable benefit.
4. Improve diagnostic rendering with source snippets and consistent diagnostic categories across all stages.
5. Add a persistent bytecode file format with versioning and compatibility rules if standalone bytecode execution is required.
6. Add property-based or fuzz testing for lexer/parser robustness and bytecode validation.
7. Profile large generated programs before making performance-driven architectural changes.
8. Expand language features only with corresponding grammar, semantic, IR, bytecode, VM, tests, and language-reference updates.

---

# 9. Conclusion

NEXUS is organized as a sequential compiler pipeline supported by modular decomposition. The Pipe-and-Filter architectural pattern fits the system because each stage transforms a structured representation and passes it to the next stage. A supporting layered view groups related compiler responsibilities into modules. The VM uses an enum-based instruction interpreter to execute bytecode, while the design applies SOLID principles to varying degrees, with especially clear separation of responsibilities and testable stage boundaries.

The report's architectural tactics focus on modifiability, testability, performance, reliability, and usability. Each tactic is tied to a concrete NEXUS component or is explicitly identified as a future recommendation. This keeps the architecture academically grounded in the course material while remaining faithful to the actual Rust implementation.

---

**NEXUS — A compiler built from the ground up.**
