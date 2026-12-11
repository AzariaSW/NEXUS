# NEXUS Language Reference

## 1. Introduction

This document specifies the lexical and syntactic features currently implemented in the NEXUS programming language.

NEXUS is a statically typed language under development. Its current front end consists of a lexical analyzer and a recursive-descent parser. This reference documents the accepted source syntax, expression precedence, AST structure, and lexical and syntactic error handling.

Semantic rules such as variable visibility, duplicate declarations, type compatibility, and valid operand types will be specified as semantic analysis is implemented. The parser does not currently enforce those rules.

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
|---|---|
| `let` | Let |
| `if` | If |
| `else` | Else |
| `while` | While |
| `print` | Print |

Keywords are case-sensitive.

### 2.3 Type Keywords

| Keyword | Token |
|---|---|
| `int` | Int |
| `float` | Float |
| `bool` | Bool |
| `string` | String |

These keywords are used in variable declaration type annotations.

## 3. Data Types and Literals

The lexer recognizes four literal categories, corresponding to the four declared language types.

### 3.1 Integer

Integer literals consist of decimal digits and are converted to Rust's `i64` representation.

```text
0
10
250
```

Values outside the supported range produce lexical errors.

### 3.2 Floating-Point

Floating-point literals contain digits before and after a decimal point and are converted to Rust's `f64` representation.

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

They are represented by the `Boolean` literal variant.

### 3.4 String

Strings can use either single or double quotation marks.

```text
"Hello NEXUS"
'Hello NEXUS'
```

Supported escape sequences:

| Sequence | Meaning |
|---|---|
| `\n` | Newline |
| `\t` | Tab |
| `\\` | Backslash |
| `\"` | Double quotation mark |
| `\'` | Single quotation mark |

Actual newline characters inside a string are not supported. Invalid escape sequences and unterminated strings produce lexical errors.

## 4. Operators

The lexer recognizes the following operators.

### 4.1 Arithmetic Operators

| Symbol | Token |
|---|---|
| `+` | Plus |
| `-` | Minus |
| `*` | Star |
| `/` | Slash |
| `%` | Percent |

### 4.2 Increment and Decrement Tokens

| Symbol | Token |
|---|---|
| `++` | PlusPlus |
| `--` | MinusMinus |

These operators are recognized by the lexer but are **not currently accepted by the parser as language constructs**.

### 4.3 Compound Assignment Tokens

| Symbol | Token |
|---|---|
| `+=` | PlusEqual |
| `-=` | MinusEqual |
| `*=` | StarEqual |
| `/=` | SlashEqual |
| `%=` | PercentEqual |

These operators are recognized by the lexer but are **not currently accepted by the parser**. The implemented assignment statement uses `=`.

### 4.4 Comparison Operators

| Symbol | Token |
|---|---|
| `==` | EqualEqual |
| `!=` | BangEqual |
| `<` | Less |
| `>` | Greater |
| `<=` | LessEqual |
| `>=` | GreaterEqual |

### 4.5 Logical Operators

| Symbol | Token |
|---|---|
| `&&` | AndAnd |
| `||` | OrOr |
| `!` | Bang |

### 4.6 Assignment

| Symbol | Token |
|---|---|
| `=` | Assign |

## 5. Punctuation

| Symbol | Token |
|---|---|
| `:` | Colon |
| `;` | Semicolon |
| `,` | Comma |
| `(` | LeftParen |
| `)` | RightParen |
| `{` | LeftBrace |
| `}` | RightBrace |

The comma is tokenized but is not currently used by a parser production.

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
program                  → { statement } EOF ;

statement                → variable_declaration
                         | assignment
                         | print_statement
                         | block
                         | if_statement
                         | while_statement ;

variable_declaration     → "let" IDENTIFIER ":" type "=" expression ";" ;

type                     → "int"
                         | "float"
                         | "bool"
                         | "string" ;

assignment               → IDENTIFIER "=" expression ";" ;

print_statement          → "print" "(" expression ")" ";" ;

block                    → "{" { statement } "}" ;

if_statement             → "if" "(" expression ")" block [ "else" block ] ;

while_statement          → "while" "(" expression ")" block ;
```

A variable declaration requires an explicit type annotation. A declaration does not use inferred types in the current grammar.

Examples:

```nexus
let age: int = 20;
let height: float = 1.75;
let active: bool = true;
let name: string = "NEXUS";
```

Assignments use a previously written identifier syntactically; whether that identifier has actually been declared is a semantic question.

```nexus
age = 25;
age = age + 1;
```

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
    count = count + 1;
}
```

### 7.3 Expressions

Expressions currently support literals, identifiers, grouping, unary operators, and binary operators.

```ebnf
expression               → logical_or ;

logical_or               → logical_and { "||" logical_and } ;

logical_and              → equality { "&&" equality } ;

equality                 → comparison { ( "==" | "!=" ) comparison } ;

comparison               → term { ( "<" | ">" | "<=" | ">=" ) term } ;

term                     → factor { ( "+" | "-" ) factor } ;

factor                   → unary { ( "*" | "/" | "%" ) unary } ;

unary                    → ( "!" | "-" ) unary
                         | primary ;

primary                  → INTEGER
                         | FLOAT
                         | BOOLEAN
                         | STRING
                         | IDENTIFIER
                         | "(" expression ")" ;
```

### 7.4 Operator Precedence and Associativity

Operators at higher levels in this table bind more tightly.

| Precedence (highest first) | Operators | Associativity |
|---|---|---|
| 1 | Unary `!`, `-` | Right |
| 2 | `*`, `/`, `%` | Left |
| 3 | `+`, `-` | Left |
| 4 | `<`, `>`, `<=`, `>=` | Left |
| 5 | `==`, `!=` | Left |
| 6 | `&&` | Left |
| 7 | `||` | Left |

For example:

```nexus
print(10 + 2 * 3);
```

is grouped as:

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
```

## 8. Abstract Syntax Tree

The parser constructs a structured AST rather than directly evaluating expressions or generating machine instructions.

The current AST defines:

- `Program`: the top-level collection of statements.
- `Stmt` and `StmtKind`: statement nodes.
- `Expr` and `ExprKind`: expression nodes.
- `Type`: the four declared types (`Int`, `Float`, `Bool`, `String`).
- `UnaryOp` and `BinaryOp`: operators represented in expressions.
- `NodeId`: a numeric identifier assigned to each constructed AST node.
- `Position` and `Span`: source-location information.

### 8.1 Statement Nodes

The implemented statement variants are:

| AST variant | Meaning |
|---|---|
| `VariableDeclaration` | A typed `let` declaration |
| `Assignment` | Assignment to an identifier |
| `Print` | Output of an expression |
| `If` | Conditional with an optional alternative branch |
| `While` | Conditional loop |
| `Block` | A sequence of nested statements |

### 8.2 Expression Nodes

The implemented expression variants are:

| AST variant | Meaning |
|---|---|
| `Literal` | Integer, float, Boolean, or string literal |
| `Identifier` | Variable reference |
| `Unary` | Unary negation or logical NOT |
| `Binary` | Binary arithmetic, comparison, equality, or logical operation |
| `Grouping` | Parenthesized expression |

Each statement and expression has a `NodeId` and a source `Span`. Spans use an inclusive start and exclusive end position. Node IDs are assigned during AST construction; they are not promised to remain stable across edits or separate parses.

## 9. Error Handling

### 9.1 Lexical Errors

The lexer reports an error message and source line and column. Recognized error conditions include:

- Unexpected characters.
- Invalid string escape sequences.
- Unterminated strings and escape sequences.
- Unterminated block comments.
- Invalid numeric literals and values outside supported ranges.
- Invalid characters following numeric literals.

The scanner collects multiple errors during a scanning operation and attempts to continue processing the remaining source when recovery is possible.

### 9.2 Syntax Errors

The parser reports syntax errors with:

- Error message.
- Line and column.
- Expected token kinds.
- Found token kind.
- Found lexeme.

The parser collects multiple errors and uses statement-level synchronization to attempt recovery. Synchronization uses statement boundaries and statement-start tokens; a closing brace is preserved so that the enclosing block parser can handle it.

Successfully parsed statements can remain in the AST even when other statements contain syntax errors. A malformed statement is not guaranteed to produce an AST node.

### 9.3 Parser and Semantic Responsibilities

The parser checks grammatical structure, not program meaning. For example, these are syntactically parseable:

```nexus
let age: int = true;
print(unknown_variable);
```

The parser does not determine whether the initializer has a compatible type or whether a referenced variable exists. Those checks belong to semantic analysis, which has not yet been implemented.

## 10. Syntax Not Yet Supported by the Parser

The lexer recognizes some tokens that do not yet participate in parser grammar productions:

- Increment and decrement: `++`, `--`.
- Compound assignment: `+=`, `-=`, `*=`, `/=`, `%=`.
- Comma punctuation: `,`.

Standalone expression statements are also not part of the current grammar. For example, `10 + 20;` is not an accepted statement.

These are lexer-recognized tokens, not currently supported NEXUS language statements.

## 11. Complete Example Program

The following program uses the currently implemented syntax. It demonstrates typed declarations, assignments, output, conditions, blocks, and a loop.

```nexus
let age: int = 20;
let count: int = 0;
let active: bool = true;
let name: string = "NEXUS";

print("Hello, " + name);

if (age >= 18 && active) {
    print("Access allowed");
} else {
    print("Access denied");
}

while (count < 3) {
    print(count);
    count = count + 1;
}
```

This example demonstrates syntactic constructs accepted by the current lexer and parser. Its semantic validity and runtime behavior will be determined by later compiler stages.

---

**End of NEXUS Language Reference**
