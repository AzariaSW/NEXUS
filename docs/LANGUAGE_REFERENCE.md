# NEXUS Language Reference

## 1. Introduction

This document specifies the currently defined lexical elements of the NEXUS programming language.

It describes the tokens recognized by the lexical analyzer, supported literal types, operators, punctuation, comments, and lexical error handling.

The syntactic and semantic rules of the language will be formally specified during the development of the parser and semantic analyzer.

## 2. Lexical Structure

The lexer reads source code as a sequence of characters and groups them into tokens.

Each token contains:

- **Kind:** The category of the token.
- **Lexeme:** The original source text.
- **Literal:** The interpreted value, when applicable.
- **Line:** The line where the token begins.
- **Column:** The column where the token begins.

### 2.1 Identifiers

Identifiers begin with an ASCII alphabetic character or an underscore.

Subsequent characters may contain ASCII letters, digits, or underscores.

Examples:

```text
name
student
_count
value123
```

### 2.2 Keywords

The following keywords are recognized:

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

These words are recognized as type-related tokens. Their declaration and type-checking rules have not yet been formally defined.

## 3. Data Types and Literals

The lexer recognizes four literal categories.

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

Floating-point literals contain digits before and after a decimal point.

Examples:

```text
3.14
0.5
100.25
```

They are converted to Rust's `f64` representation. Non-finite or out-of-range values produce lexical errors.

### 3.3 Boolean

Two boolean literals are recognized:

```text
true
false
```

They are represented by the `Boolean` literal variant.

### 3.4 String

Strings can use either single or double quotation marks.

Examples:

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

Actual newline characters inside a string are not supported.

Invalid escape sequences and unterminated strings produce lexical errors.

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

### 4.2 Increment and Decrement

| Symbol | Token |
|---|---|
| `++` | PlusPlus |
| `--` | MinusMinus |

### 4.3 Compound Assignment

| Symbol | Token |
|---|---|
| `+=` | PlusEqual |
| `-=` | MinusEqual |
| `*=` | StarEqual |
| `/=` | SlashEqual |
| `%=` | PercentEqual |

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

**Operator precedence and associativity:** Not yet formally specified. These rules will be established during parser design.

## 5. Punctuation

The following punctuation symbols are recognized:

| Symbol | Token |
|---|---|
| `:` | Colon |
| `;` | Semicolon |
| `,` | Comma |
| `(` | LeftParen |
| `)` | RightParen |
| `{` | LeftBrace |
| `}` | RightBrace |

## 6. Comments

NEXUS currently recognizes two comment styles.

### 6.1 Single-Line Comments

Begin with `//` and continue until the end of the line.

```text
// This is a comment
let age = 20;
```

### 6.2 Block Comments

Begin with `/*` and end with `*/`.

```text
/*
This is a block comment.
It can span multiple lines.
*/
```

Comments are ignored by the lexer and do not produce tokens.

Unterminated block comments produce lexical errors.

## 7. Whitespace

The lexer ignores the following whitespace characters:

- Space
- Horizontal tab
- Carriage return
- Newline

Line and column positions are tracked during scanning.

## 8. Lexical Errors

The lexer reports errors using the following information:

- Error message
- Line number
- Column number

Recognized error conditions include:

- Unexpected characters
- Invalid string escape sequences
- Unterminated strings
- Unterminated escape sequences
- Unterminated block comments
- Invalid numeric literals
- Integer and floating-point values outside their supported ranges
- Invalid characters following numeric literals

The scanner collects multiple errors during a scanning operation and attempts to continue processing the remaining source.

## 9. Token Categories

The implementation defines the following token categories:

- Keywords
- Type keywords
- Identifiers
- Integer literals
- Float literals
- Boolean literals
- String literals
- Arithmetic operators
- Increment and decrement operators
- Compound assignment operators
- Comparison operators
- Logical operators
- Assignment
- Punctuation
- End-of-file token (`Eof`)

## 10. Grammar and Semantic Rules

The complete EBNF grammar, operator precedence, associativity, scoping rules, and type rules will be specified as the parser and semantic analyzer are designed.

These rules are intentionally not assumed from the current token definitions.

## 11. Example Source

The following example demonstrates several lexical features:

```text
let age: int = 20;
let height: float = 1.75;
let active: bool = true;
let message: string = "Hello\nNEXUS";

if age >= 18 {
    print (message);
}
```

This example demonstrates token recognition only. Its complete syntactic and semantic validity will depend on the grammar and compiler stages developed later.

---

**End of NEXUS Language Reference**