// lib.rs

mod calculate;
mod evaluator;
mod parser;
mod token;

pub use calculate::{CalculateError, calculate};
pub use evaluator::{EvaluationError, evaluate};
pub use parser::{Expr, Parser, ParserError};
pub use token::{LexerError, Token, tokenize};
