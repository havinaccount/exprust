use crate::{EvaluationError, LexerError, ParserError, evaluator::evaluate, parse, tokenize};

/// Custom type for calculation errors
#[allow(dead_code)]
#[derive(Debug)]
pub enum CalculateError {
    /// A wrapper for a Lexer error
    Lexer(LexerError),
    /// A wrapper for a Parser error
    Parser(ParserError),
    /// A wrapper for a Evaluation error
    Evaluation(EvaluationError),
}

/// Evaluates an arithmetic expression.
///
/// # Examples
///
/// ```
/// let result = arithlib::calculate("1 + 2 * 3");
/// assert_eq!(result.unwrap(), 7);
/// ```
pub fn calculate(input: &str) -> Result<i64, CalculateError> {
    let tokens = Result::map_err(tokenize(input), CalculateError::Lexer)?;
    let expr = Result::map_err(parse(tokens), CalculateError::Parser)?;

    Result::map_err(evaluate(&expr), CalculateError::Evaluation)
}

// calculate.rs
impl std::fmt::Display for CalculateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalculateError::Lexer(e) => write!(f, "lexer error: {e}"),
            CalculateError::Parser(e) => write!(f, "parser error: {e}"),
            CalculateError::Evaluation(e) => write!(f, "evaluation error: {e}"),
        }
    }
}

impl std::error::Error for CalculateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CalculateError::Lexer(e) => Some(e),
            CalculateError::Parser(e) => Some(e),
            CalculateError::Evaluation(e) => Some(e),
        }
    }
}
