use crate::{
    EvaluationError, LexerError, ParserError, evaluator::evaluate, parser::Parser, tokenize,
};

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
/// let result = exprust::calculate("1 + 2 * 3");
/// assert_eq!(result.unwrap(), 7);
/// ```
pub fn calculate(input: &str) -> Result<i64, CalculateError> {
    let tokens = tokenize(input).map_err(CalculateError::Lexer)?;
    let expr = Parser::new(tokens)
        .parse()
        .map_err(CalculateError::Parser)?;

    evaluate(&expr).map_err(CalculateError::Evaluation)
}
