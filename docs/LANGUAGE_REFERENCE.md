# NEXUS Language Reference

## 1. Introduction

NEXUS is a statically typed programming language implemented in Rust. It supports variable declarations, assignments, expressions, conditional statements, loops, and output through print statements.

The language currently supports four data types:

- `int`
- `float`
- `bool`
- `string`

NEXUS programs are processed through a multi-stage compiler consisting of:

1. Lexical analysis.
2. Syntax analysis and AST construction.
3. Semantic analysis.
4. Intermediate representation generation.
5. Code optimization.
6. Bytecode generation and validation.
7. Execution through the NEXUS virtual machine.

This document specifies the language's lexical structure, grammar, operators, type system, scope rules, and supported constructs.

The grammar and semantic rules in this document describe the language constructs accepted by the current parser and compiler.

---

## 2. Lexical Structure

The lexer reads source code as a sequence of characters and groups them into tokens.

Each token contains:

- **Kind:** The category of the token.
- **Lexeme:** The original source text.
- **Literal:** The interpreted value, when applicable.
- **Line:** The line where the token begins.
- **Column:** The column where the token begins.

### 2.1 Identifiers

Identifiers begin with an ASCII alphabetic character or an underscore. Subsequent characters may contain ASCII letters, digits, or underscores.

Examples:

```text
name
student
_count
value123
```

### 2.2 Keywords

| Keyword | Token |
| ------- | ----- |
| `let`   | Let   |
| `if`    | If    |
| `else`  | Else  |
| `while` | While |
| `print` | Print |

Keywords are case-sensitive.

### 2.3 Type Keywords

| Keyword  | Token  |
| -------- | ------ |
| `int`    | Int    |
| `float`  | Float  |
| `bool`   | Bool   |
| `string` | String |

These keywords are used in variable declaration type annotations.

---

## 3. Data Types and Literals

NEXUS currently supports four data types.

### 3.1 Integer

Integer literals consist of decimal digits and are converted to Rust's `i64` representation.

Examples:

```text
0
10
250
```

Values outside the supported range produce lexical errors.

### 3.2 Floating-Point

Floating-point literals contain digits before and after a decimal point and are converted to Rust's `f64` representation.

Examples:

```text
3.14
0.5
100.25
```

Non-finite or out-of-range values produce lexical errors.

### 3.3 Boolean

The Boolean literals are:

```text
true
false
```

They are represented by the Boolean literal variant.

### 3.4 String

Strings can use either single or double quotation marks.

Examples:

```text
"Hello NEXUS"
'Hello NEXUS'
```

Supported escape sequences:

| Sequence | Meaning               |
| -------- | --------------------- |
| `\n`     | Newline               |
| `\t`     | Tab                   |
| `\\`     | Backslash             |
| `\"`     | Double quotation mark |
| `\'`     | Single quotation mark |

Actual newline characters inside a string are not supported. Invalid escape sequences and unterminated strings produce lexical errors.

---

## 4. Operators

The lexer recognizes the following operators.

### 4.1 Arithmetic Operators

| Symbol | Token   |
| ------ | ------- |
| `+`    | Plus    |
| `-`    | Minus   |
| `*`    | Star    |
| `/`    | Slash   |
| `%`    | Percent |

### 4.2 Increment and Decrement

| Symbol | Token      | Meaning                  |
| ------ | ---------- | ------------------------ |
| `++`   | PlusPlus   | Increment by one         |
| `--`   | MinusMinus | Decrement by one         |

Both prefix and postfix forms are supported as statements and expressions:

```nexus
let count: int = 1;
count++;
++count;
print(count++); // prints the old value, then increments
print(++count); // increments first, then prints the new value
```

Increment and decrement apply to `int` variables only. Both forms update the variable by one. In an expression, postfix (`count++` / `count--`) evaluates to the value before the update, while prefix (`++count` / `--count`) evaluates to the value after the update.

### 4.3 Compound Assignment

| Symbol | Token        | Equivalent operation |
| ------ | ------------ | -------------------- |
| `+=`   | PlusEqual    | `x = x + value`      |
| `-=`   | MinusEqual   | `x = x - value`      |
| `*=`   | StarEqual    | `x = x * value`      |
| `/=`   | SlashEqual   | `x = x / value`      |
| `%=`   | PercentEqual | `x = x % value`      |

Compound assignments are supported as statements:

```nexus
let total: int = 10;
total += 5;
total -= 2;
total *= 3;
total /= 2;
total %= 4;
```

The resulting operation must satisfy the same operand and assignment type rules as its expanded form. In particular, `+=` can perform string concatenation when the target is a string.

### 4.4 Comparison Operators

| Symbol | Token        |
| ------ | ------------ |
| `==`   | EqualEqual   |
| `!=`   | BangEqual    |
| `<`    | Less         |
| `>`    | Greater      |
| `<=`   | LessEqual    |
| `>=`   | GreaterEqual |

### 4.5 Logical Operators

| Symbol | Token  |
| ------ | ------ |
| `&&`   | AndAnd |
| `||`   | OrOr   |
| `!`    | Bang   |

### 4.6 Assignment

| Symbol | Token  |
| ------ | ------ |
| `=`    | Assign |

---

## 5. Punctuation

| Symbol | Token      |
| ------ | ---------- |
| `:`    | Colon      |
| `;`    | Semicolon  |
| `,`    | Comma      |
| `(`    | LeftParen  |
| `)`    | RightParen |
| `{`    | LeftBrace  |
| `}`    | RightBrace |

The comma is tokenized but is not currently used by a parser production.

---

## 6. Comments and Whitespace

### 6.1 Single-Line Comments

Single-line comments begin with `//` and continue until the end of the line.

```nexus
// This is a comment
let age: int = 20;
```

### 6.2 Block Comments

Block comments begin with `/*` and end with `*/`. They can span multiple lines.

```nexus
/*
This is a block comment.
It can span multiple lines.
*/
```

Comments are ignored by the lexer and do not produce tokens. Unterminated block comments produce lexical errors.

### 6.3 Whitespace

The lexer ignores spaces, horizontal tabs, carriage returns, and newlines. Line and column positions are tracked during scanning.

---

## 7. Syntax and Grammar

The parser is a handwritten recursive-descent parser with one-token lookahead. It parses the token sequence and constructs an Abstract Syntax Tree (AST).

The grammar below describes the constructs currently accepted by the parser.

### 7.1 EBNF Notation

- `→` means “is defined as”.
- `|` separates alternatives.
- `{ ... }` means zero or more repetitions.
- `[ ... ]` means an optional element.
- Quoted strings represent literal tokens.
- `IDENTIFIER` and literal names represent token categories.

### 7.2 Program and Statements

```ebnf
program                 → { statement } EOF ;

statement               → variable_declaration
                        | assignment
                        | print_statement
                        | block
                        | if_statement
                        | while_statement ;

variable_declaration    → "let" IDENTIFIER ":" type "=" expression ";" ;

type                    → "int"
                        | "float"
                        | "bool"
                        | "string" ;

assignment              → IDENTIFIER assignment_operator expression ";"
                        | IDENTIFIER increment_operator ";"
                        | increment_operator IDENTIFIER ";" ;

assignment_operator     → "=" | "+=" | "-=" | "*=" | "/=" | "%=" ;

increment_operator      → "++" | "--" ;

print_statement         → "print" "(" expression ")" ";" ;

block                   → "{" { statement } "}" ;

if_statement            → "if" "(" expression ")" block [ "else" block ] ;

while_statement         → "while" "(" expression ")" block ;
```

A variable declaration requires an explicit type annotation. Type inference is not part of the current grammar.

Examples:

```nexus
let age: int = 20;
let height: float = 1.75;
let active: bool = true;
let name: string = "NEXUS";
```

Assignments support ordinary, compound, and increment/decrement forms:

```nexus
age = 25;
age += 1;
age -= 1;
age++;
++age;
```

The parser checks whether the assignment has the correct grammatical structure. Semantic analysis checks whether the variable exists and whether the assigned value has a compatible type.

Compound assignment follows the type rules of the equivalent binary operation. For example, `total += 2` requires a valid `total + 2` operation and a result compatible with the declared type of `total`. String `+=` uses the language's string-concatenation behavior.

Increment and decrement update an existing `int` variable by exactly one. They are also valid expressions, including inside `print(...)` and larger expressions. Postfix evaluates to the original value before updating; prefix updates first and evaluates to the new value. Applying either form to `float`, `bool`, or `string` variables produces a semantic error.

Print statements require parentheses and a semicolon:

```nexus
print("Hello, NEXUS");
print(age);
print("Total: " + "ready");
```

Blocks contain zero or more statements. Nested blocks are permitted:

```nexus
{
    let count: int = 1;

    {
        print(count);
    }
}
```

Conditional statements require a parenthesized condition and a block for each branch. The `else` branch is optional:

```nexus
if (age >= 18) {
    print("Adult");
} else {
    print("Minor");
}
```

While statements require a parenthesized condition and a block body:

```nexus
while (count < 5) {
    print(count);
    count++;
}
```

### 7.3 Expressions

Expressions currently support literals, identifiers, grouping, prefix and postfix increment/decrement, unary operators, and binary operators.

```ebnf
expression              → logical_or ;

logical_or              → logical_and { "||" logical_and } ;

logical_and             → equality { "&&" equality } ;

equality                → comparison { ( "==" | "!=" ) comparison } ;

comparison              → term { ( "<" | ">" | "<=" | ">=" ) term } ;

term                    → factor { ( "+" | "-" ) factor } ;

factor                  → unary { ( "*" | "/" | "%" ) unary } ;

unary                   → ( "++" | "--" ) IDENTIFIER
                        | ( "!" | "-" ) unary
                        | postfix ;

postfix                 → IDENTIFIER [ "++" | "--" ]
                        | primary ;

primary                 → INTEGER
                        | FLOAT
                        | BOOLEAN
                        | STRING
                        | IDENTIFIER
                        | "(" expression ")" ;
```

The grammar restricts prefix and postfix increment/decrement operands to identifiers. They cannot be applied directly to literals, grouped expressions, or arbitrary computed expressions.

### 7.4 Operator Precedence and Associativity

Operators at higher levels in this table bind more tightly.

| Precedence (highest first) | Operators | Associativity |
|---|---|---|
| 1 | Postfix `++`, `--` | Left |
| 2 | Prefix `++`, `--`, unary `!`, `-` | Right |
| 3 | `*`, `/`, `%` | Left |
| 4 | `+`, `-` | Left |
| 5 | `<`, `>`, `<=`, `>=` | Left |
| 6 | `==`, `!=` | Left |
| 7 | `&&` | Left |
| 8 | `||` | Left |

For example:

```nexus
print(10 + 2 * 3);

let count: int = 4;
print(count++); // 4, then count becomes 5
print(++count); // count becomes 6, then prints 6
```

The arithmetic expression is grouped as:

```text
10 + (2 * 3)
```

Parentheses can override the normal precedence:

```nexus
print((10 + 2) * 3);
```

Binary operators at the same precedence level are parsed left-associatively. For example:

```nexus
print(10 - 3 - 2);
```

is grouped as:

```text
(10 - 3) - 2
```</Writing

---

### 8.1 Type System

NEXUS uses four static types:

| NEXUS type | Semantic type | Description           |
| ---------- | ------------- | --------------------- |
| `int`      | Int           | Integer values        |
| `float`    | Float         | Floating-point values |
| `bool`     | Bool          | Boolean values        |
| `string`   | String        | Text values           |

NEXUS uses strict type checking for declarations, assignments, and most operations.

There are no general implicit conversions between numeric types. For example, an integer cannot automatically be converted to a float during arithmetic.

String concatenation is a special case: when either operand of the `+` operator is a string, the other operand is converted to its textual representation. The result is a string.

This behavior is described in Section 8.4.

### 8.2 Variable Declaration

A variable must be declared before it can be referenced.

The initializer must have exactly the same type as the declared variable type.

Valid:

```nexus
let age: int = 20;
let height: float = 1.75;
let active: bool = true;
let name: string = "NEXUS";
```

Invalid:

```nexus
let age: int = 20.5;
```

The initializer has type `float`, but the declaration requires `int`.

A variable cannot be declared more than once in the same scope.

```nexus
let age: int = 20;
let age: int = 25; // Duplicate declaration
```

The initializer is analyzed before the new variable is declared. This means a declaration initializer can resolve an existing variable from an outer scope, but cannot refer to itself if no outer declaration exists.

### 8.3 Variable Assignment

An assignment target must refer to a declared variable.

The type of the assigned expression must match the variable's declared type.

Valid:

```nexus
let age: int = 20;
age = 25;
```

Invalid:

```nexus
let age: int = 20;
age = "twenty";
```

The assigned expression has type `string`, while `age` requires `int`.

### 8.4 Arithmetic and String Concatenation

Arithmetic operations require compatible operand types.

| Operator | Accepted operands             | Result   |
| -------- | ------------------------------ | -------- |
| `+`      | `int`, `int`                   | `int`    |
| `+`      | `float`, `float`               | `float`  |
| `+`      | `string`, `string`             | `string` |
| `+`      | `string` with any supported type | `string` |
| `+`      | Any supported type with `string` | `string` |
| `-`      | `int`, `int`                   | `int`    |
| `-`      | `float`, `float`               | `float`  |
| `*`      | `int`, `int`                   | `int`    |
| `*`      | `float`, `float`               | `float`  |
| `/`      | `int`, `int`                   | `int`    |
| `/`      | `float`, `float`               | `float`  |
| `%`      | `int`, `int`                   | `int`    |

#### String Concatenation

The `+` operator performs string concatenation when at least one operand has type `string`.

Non-string operands are converted to their textual representation before concatenation.

Examples:

```nexus
let name: string = "NEXUS";
let age: int = 20;
let height: float = 1.75;
let active: bool = true;

print("Hello " + name);
print("Age: " + age);
print("Height: " + height);
print(active + " is active");
print(age + " years old");
```

String concatenation works regardless of which operand is the string.

#### Numeric Arithmetic
When neither operand is a string, normal arithmetic type rules apply.

Examples:
```nexus
let total: int = 10 + 20;
let average: float = 10.5 + 2.5;
let remainder: int = 10 % 3;
```

Mixing integer and floating-point operands is not allowed:

```nexus
let result: float = 10 + 2.5;
```

This expression is rejected because the operands have different types.

Other incompatible combinations remain invalid:

```nexus
print(10 + true);
```

This expression is rejected because neither operand is a string and the operands have incompatible types.

### 8.5 Comparison and Equality Operations

Relational operators require two operands of the same numeric type.

| Operators            | Accepted operands    | Result |
| -------------------- | -------------------- | ------ |
| `<`, `>`, `<=`, `>=` | `int` with `int`     | `bool` |
| `<`, `>`, `<=`, `>=` | `float` with `float` | `bool` |

Equality operators require operands of the same type.

| Operators  | Accepted operands | Result |
| ---------- | ----------------- | ------ |
| `==`, `!=` | Same types        | `bool` |

Examples:

```nexus
let age: int = 20;
let adult: bool = age >= 18;

let same: bool = age == 20;
let names_match: bool = "NEXUS" == "NEXUS";
let flags_match: bool = true != false;
```

Relational comparisons between strings or Boolean values are not supported.

### 8.6 Logical Operations

Logical operators accept Boolean operands only.

| Operator | Required operands | Result |
| -------- | ----------------- | ------ |
| `&&`     | `bool`, `bool`    | `bool` |
| `||`     | `bool`, `bool`    | `bool` |
| `!`      | `bool`            | `bool` |

Examples:

```nexus
let active: bool = true;
let allowed: bool = active && true;
let denied: bool = !active;
```

**Logical AND (&&) and logical OR (||) use eager evaluation. Both operands are evaluated from left to right before the logical operation is performed. The operators do not currently implement short-circuit evaluation.**

### 8.7 Unary Operations

Unary negation (`-`) accepts numeric values.

Logical NOT (`!`) accepts Boolean values.

| Operator | Accepted operand | Result  |
| -------- | ---------------- | ------- |
| `-`      | `int`            | `int`   |
| `-`      | `float`          | `float` |
| `!`      | `bool`           | `bool`  |

Examples:

```nexus
let negative: int = -10;
let temperature: float = -2.5;
let inactive: bool = !true;
```

### 8.8 Conditions

The condition of an `if` or `while` statement must have type `bool`.

Valid:

```nexus
let age: int = 20;

if (age >= 18) {
    print("Adult");
}
```

Invalid:

```nexus
if (age) {
    print("Adult");
}
```

The expression `age` has type `int`, not `bool`.

### 8.9 Print Statements

The `print` statement accepts expressions of all four supported types:

```nexus
print(100);
print(3.14);
print(true);
print("Hello NEXUS");
```

### 8.10 Runtime Arithmetic Behavior

Document:
1. Integer division and truncation.
2. Division-by-zero errors.
3. Modulo-by-zero errors.
4. Integer overflow behavior.
5. Floating-point arithmetic behavior.

---

## 9. Scope and Symbol Table

The semantic analyzer uses a symbol table to track declared variables and their types.

### 9.1 Scope Rules

The global program has a global scope. Each nested block introduces a new scope.

The following rules apply:

1. A variable declared in the global scope is visible in nested scopes.
2. A variable declared in an outer scope is visible in its nested scopes.
3. A variable declared inside a block is not visible outside that block.
4. A nested scope may declare a variable with the same name as a variable in an outer scope. This is called **shadowing**.
5. Two variables with the same name cannot be declared in the same scope.

Example:

```nexus
let value: int = 10;

{
    let value: float = 2.5;
    print(value);
}

print(value);
```

Inside the block, `value` refers to the inner `float` variable. Outside the block, it refers to the outer `int` variable.

### 9.2 Symbol Information

Each declared variable is represented by a symbol containing:

- **Symbol ID:** Unique identifier assigned to the symbol.
- **Name:** Variable name.
- **Type:** Declared semantic type.
- **Scope ID:** Scope in which the variable was declared.
- **Declaration Span:** Source location of its declaration.

The symbol table also stores scope relationships, including parent and child scopes.

### 9.3 Variable Resolution

When an identifier is encountered, the analyzer searches the current scope first.

If the variable is not found, the analyzer searches the parent scope, continuing outward until it finds a matching declaration or reaches the global scope.

If no declaration is found, an undeclared-variable error is reported.

The analyzer records resolved variable references using their AST node identifiers and corresponding symbol IDs.

---

## 10. Abstract Syntax Tree

The parser constructs a structured AST rather than directly evaluating expressions or generating machine instructions.

The current AST defines:

- `Program`: The top-level collection of statements.
- `Stmt` and `StmtKind`: Statement nodes.
- `Expr` and `ExprKind`: Expression nodes.
- `Type`: The four declared types (`Int`, `Float`, `Bool`, `String`).
- `UnaryOp` and `BinaryOp`: Operators represented in expressions.
- `NodeId`: A numeric identifier assigned to each constructed AST node.
- `Position` and `Span`: Source-location information.

### 10.1 Statement Nodes

The implemented statement variants are:

| AST variant           | Meaning                                         |
| --------------------- | ----------------------------------------------- |
| `VariableDeclaration` | A typed `let` declaration                       |
| `Assignment`          | Assignment to an identifier                     |
| `Print`               | Output of an expression                         |
| `If`                  | Conditional with an optional alternative branch |
| `While`               | Conditional loop                                |
| `Block`               | A sequence of nested statements                 |

### 10.2 Expression Nodes

The implemented expression variants are:

| AST variant  | Meaning                                                       |
| ------------ | ------------------------------------------------------------- |
| `Literal`    | Integer, float, Boolean, or string literal                    |
| `Identifier` | Variable reference                                            |
| `Unary`      | Unary negation or logical NOT                                 |
| 'Increment'  | Prefix or postfix increment/decrement of an integer variable. |
| `Binary`     | Binary arithmetic, comparison, equality, or logical operation |
| `Grouping`   | Parenthesized expression                                      |

Each statement and expression has a `NodeId` and a source `Span`. Spans use an inclusive start and exclusive end position.

Node IDs are assigned during AST construction. They are not guaranteed to remain stable across edits or separate parses.

---

## 11. Semantic Analysis Results

The semantic analyzer produces a structured result containing information gathered while traversing the AST.

The result includes:

| Result field       | Description                                               |
| ------------------ | --------------------------------------------------------- |
| `expression_types` | Maps expression node IDs to their inferred semantic types |
| `resolved_symbols` | Maps AST node IDs to resolved symbol IDs                  |
| `symbols`          | All symbol records created during analysis                |
| `scopes`           | Scope records and their relationships                     |
| `events`           | Ordered semantic events generated during analysis         |
| `errors`           | Semantic errors encountered during analysis               |

### 11.1 Semantic Events

The analyzer records structured events that describe important actions during semantic analysis.

Implemented event categories include:

- `ScopeEntered`: A new scope is entered.
- `ScopeExited`: A scope is exited.
- `VariableDeclared`: A variable is successfully declared.
- `VariableResolved`: A variable reference is resolved.
- `ExpressionTyped`: An expression is assigned a semantic type.
- `ErrorReported`: A semantic error is reported.

These events provide an ordered record of semantic-analysis activity. They are included in the semantic result and diagnostic report to preserve information about scope changes, declaration, identifier resolution, expression typing, and reported errors.

---

## 12. Error Handling

NEXUS separates errors into lexical, syntactic, and semantic categories.

### 12.1 Lexical Errors

The lexer reports an error message and source line and column.

Recognized error conditions include:

- Unexpected characters.
- Invalid string escape sequences.
- Unterminated strings and escape sequences.
- Unterminated block comments.
- Invalid numeric literals and values outside supported ranges.
- Invalid characters following numeric literals.

The scanner collects multiple errors during a scanning operation and attempts to continue processing the remaining source when recovery is possible.

### 12.2 Syntax Errors

The parser reports syntax errors with:

- Error message.
- Line and column.
- Expected token kinds.
- Found token kind.
- Found lexeme.

The parser collects multiple errors and uses statement-level synchronization to attempt recovery. Synchronization uses statement boundaries and statement-start tokens. A closing brace is preserved so that the enclosing block parser can handle it.

Successfully parsed statements can remain in the AST even when other statements contain syntax errors. A malformed statement is not guaranteed to produce an AST node.

### 12.3 Semantic Errors

Semantic errors occur when a syntactically valid program violates the language's variable or type rules.

Implemented semantic error categories include:

| Error                      | Meaning                                                               |
| -------------------------- | --------------------------------------------------------------------- |
| Duplicate declaration      | A variable is declared more than once in the same scope               |
| Undeclared variable        | A variable is referenced or assigned without a visible declaration    |
| Type mismatch              | An expression's type does not match the required type                 |
| Invalid unary operation    | A unary operator is used with an unsupported operand type             |
| Invalid binary operation   | A binary operator is used with incompatible operand types             |
| Non-Boolean condition      | An `if` or `while` condition does not have type `bool`                |
| Invalid increment operation| Increment/decrement is applied to a variable that is not of type int. |

Semantic diagnostics include the relevant AST node ID and source span. The compiler report displays the source location and error message.

The analyzer attempts to continue after semantic errors so that multiple independent problems can be reported in one analysis run.

### 12.4 Compiler Stage Responsibilities

The compiler stages have separate responsibilities:

| Stage             | Responsibility                                                           |
| ----------------- | ------------------------------------------------------------------------ |
| Lexical analysis  | Recognizes tokens and reports invalid character sequences                |
| Syntax analysis   | Checks grammatical structure and constructs the AST                      |
| Semantic analysis | Checks types, declarations, variable visibility, and expression validity |

For example:

```nexus
let age: int = true;
print(unknown_variable);
```

Both statements can be syntactically parsed. However, semantic analysis reports that the initializer has the wrong type and that `unknown_variable` has not been declared.

---

## 13. Syntax Not Yet Supported by the Parser

The comma token (`,`) is recognized by the lexer but is not used by a parser production.

Standalone expression statements are not part of the current grammar. For example, `10 + 20;` is not an accepted statement. Increment/decrement expressions are supported within other expressions, but a bare expression such as `value++;` is parsed through the dedicated assignment-statement form.

---


## 14. Complete Example Program

The following program demonstrates the currently supported language features.

```nexus
let age: int = 20;
let count: int = 0;
let active: bool = true;
let name: string = "NEXUS";
let height: float = 1.75;

print("Hello, " + name);
print("Age: " + age);
print("Height: " + height);
print(active + " is active");

if (age >= 18 && active) {
    print("Access allowed");
} else {
    print("Access denied");
}

while (count < 3) {
    print("Count: " + count++);
}

{
    let Mother_age: int = 0;
    Mother_age += age ;
    print("Inner age: " + Mother_age);
}

print("Original age: " + --age);
```

This program demonstrates:

- Explicit variable type declarations.
- Integer, floating-point, Boolean, and string values.
- String concatenation.
- Arithmetic and comparison operations.
- Logical expressions.
- Conditional statements.
- While loops.
- Nested scopes and variable shadowing.
- Variable assignment and resolution.
- Compound assignment operators.
- Prefix and postfix integer increment/decrement.

The program can be compiled and executed by the NEXUS compiler.

---

## 15. Current Implementation Limitations

NEXUS currently supports a limited set of language constructs.

The following features are not currently implemented:

- Functions and function calls.
- Arrays and collections.
- User-defined types.
- Explicit type conversion.
- Input statements.
- Standalone expression statements.
- Function parameters and return values.
- A standard library and advanced runtime facilities.
- Persistent bytecode serialization and loading.
- Debugger and language-server integration.

These features may be considered in later versions of NEXUS.

---

**End of NEXUS Language Reference**
