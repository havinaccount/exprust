#![warn(missing_docs)]
#![warn(missing_debug_implementations)]
#![forbid(unsafe_code)]
#![warn(clippy::all)]
//! # arithlib
//! A lightweight arithmetic expression parser and evaluator written in Rust.
//!
//! `arithlib` converts arithmetic expressions into an Abstract Syntax Tree (AST) and evaluates them using a recursive descent parser and checked integer arithmetic.
//!
//! ## Features
//!
//! - Arithmetic operations: addition, subtraction, multiplication, and division.
//! - Parenthesized expressions.
//! - Operator precedence and left associativity.
//! - Recursive descent parsing.
//! - Abstract Syntax Tree (AST) representation.
//! - Checked arithmetic with overflow detection.
//! - Explicit error handling using Rust's `Result` and `Option`.
//! - No external dependencies.
//!
//! ## Documentation
//!
//! - [Usage](https://github.com/havinaccount/arithlib/blob/main/docs/USAGE.md): calling `calculate` and handling its result.
//! - [Syntax](https://github.com/havinaccount/arithlib/blob/main/docs/SYNTAX.md): supported operators, precedence, and limitations.
//! - [Errors](https://github.com/havinaccount/arithlib/blob/main/docs/ERRORS.md): understanding and handling failures.
//! - [Contributing](https://github.com/havinaccount/arithlib/blob/main/CONTRIBUTING.md): building, testing, and checking changes.
#![doc = include_str!("../README.md")]
#![doc = "\n\n---\n\n"]
#![doc = include_str!("../docs/USAGE.md")]
#![doc = include_str!("../docs/SYNTAX.md")]
#![doc = include_str!("../docs/ERRORS.md")]
mod calculate;
mod evaluator;
mod parser;
mod token;

pub use calculate::{CalculateError, calculate};
pub use evaluator::{EvaluationError, evaluate};
pub use parser::{BinaryOp, Expr, ParserError, parse};
pub use token::{LexerError, Token, tokenize};
