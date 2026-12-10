//! # exprust
//! A lightweight arithmetic expression parser and evaluator written in Rust.
//!
//! `exprust` converts arithmetic expressions into an Abstract Syntax Tree (AST) and evaluates them using a recursive descent parser and checked integer arithmetic.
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

mod calculate;
mod evaluator;
mod parser;
mod token;

pub use calculate::{CalculateError, calculate};
pub use evaluator::EvaluationError;
pub use parser::{Expr, ParserError};
pub use token::{LexerError, Token, tokenize};
