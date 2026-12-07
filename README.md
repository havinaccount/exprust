# exprust

A lightweight arithmetic expression parser and evaluator written in Rust.

`exprust` converts arithmetic expressions into an Abstract Syntax Tree (AST) and evaluates them using a recursive descent parser and checked integer arithmetic.

## Features

- Arithmetic operations: addition, subtraction, multiplication, and division.
- Parenthesized expressions.
- Operator precedence and left associativity.
- Recursive descent parsing.
- Abstract Syntax Tree (AST) representation.
- Checked arithmetic with overflow detection.
- Explicit error handling using Rust's `Result` and `Option`.
- No external dependencies.

## Installation

Add `exprust` to your `Cargo.toml`:

```toml
[dependencies]
exprust = { git = "https://github.com/havinaccount/exprust" }
```

- `crates.io` publication is coming soon.

## Usage

```rust
use exprust::calculate;

fn main() {
    let result = calculate("1 + 2 * (3 + 4)");

    println!("{:?}", result);
}
```

Output:

```text
Ok(15)
```

- Explicitly handling error:

```rust
use exprust::calculate;

fn main() {
    match calculate("1 + 2 * (3 + 4)") {
        Ok(result) => println!("{result}"),
        Err(error) => eprintln!("Calculation failed: {error:?}"),
    }
}
```

Output:

```text
15
```

`calculate()` returns a `Result`, allowing errors to be handled without panicking.

- Integer-division example:

```rust
use exprust::{CalculateError, calculate};

fn main() -> Result<(), CalculateError> {
    println!("{}", calculate("7 / 2")?);

    Ok(())
}
```

Output:

```text
3
```

## Supported Operations

| Operator | Operation            |
|:--------:|----------------------|
|   `+`    | Addition             |
|   `-`    | Subtraction          |
|   `*`    | Multiplication       |
|   `/`    | Integer division     |
|   `()`   | Grouping expressions |

Operator precedence follows conventional arithmetic rules. Parentheses can override the default precedence.

## Limitations

- Unary operators are not supported. Expressions such as -5, +3, and 2 * -3 are not currently supported.

- Only integer arithmetic using i64 is supported.

- Floating-point numbers are not supported.

## Architecture

The library consists of three main processing stages:

```text
       Source Expression
               |
               v
          Tokenizer
               |
               v
             Parser
               |
               v
       Abstract Syntax Tree
               |
               v
           Evaluator
               |
               v
          Result<i64>
```

### How does it work?

The library processes expressions through tokenization, parsing, AST construction, and evaluation.

## Error Handling

The library uses Rust's `Result` type to represent operations that can fail.

Errors are handled explicitly rather than silently producing invalid results.

## Project Status

**Version:** 0.1.0

This project is under active development. Its current focus is integer-based arithmetic expression parsing and evaluation.

## License

See the `LICENSE` file for licensing information.
