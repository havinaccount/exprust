use crate::{EvaluationError, LexerError, Parser, ParserError, evaluate, tokenize};

#[allow(dead_code)]
#[derive(Debug)]
pub enum CalculateError {
    Lexer(LexerError),
    Parser(ParserError),
    Evaluation(EvaluationError),
}

pub fn calculate(input: &str) -> Result<i64, CalculateError> {
    let tokens = tokenize(input).map_err(CalculateError::Lexer)?;
    let expr = Parser::new(tokens)
        .parse()
        .map_err(CalculateError::Parser)?;

    evaluate(&expr).map_err(CalculateError::Evaluation)
}
