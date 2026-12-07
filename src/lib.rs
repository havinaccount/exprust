// lib.rs

mod evaluator;
mod parser;
mod token;

pub use evaluator::{EvaluationError, evaluate};
pub use parser::{Expr, Parser, ParserError};
pub use token::{LexerError, Token, tokenize};
