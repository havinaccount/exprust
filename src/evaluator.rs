/// Custom error types for Evaluation Errors
#[derive(Debug)]
pub enum EvaluationError {
    /// Resembling getting a invalid AST (Abstract Syntax Tree)
    InvalidAST,
    /// Division on zero after evaluation
    DivisionByZero,
    /// The result is bigger than `i64` limits
    Overflow,
}

use crate::{Expr, Token};

/// Evaluates a given AST (Abstract Syntax Tree) and returns the final result or an `EvaluationError`.
///
/// The input must be a valid AST.
///
/// # Arguments
///
/// * `&Expr` - A reference to a valid expression (that is correct)
///
/// # Returns
///
/// * A `Result` containing an `i64` or `EvaluationError`
///
/// # Examples
///
/// Evaluating a valid AST:
///
/// ```rust
// / use exprust::{Parser, ParserError, evaluator::evaluate, tokenize};
// / // Using `unwrap()` because the operation is guaranteed to be safe
// / fn main() -> Result<(), ParserError> {
// /     let result = Parser::new(tokenize("1 + 2 * (3 + 4)").unwrap()).parse()?;
// /
// /     println!("{}", evaluate(&result).unwrap());
// /     Ok(())
// / }
/// ```
pub(crate) fn evaluate(expr: &Expr) -> Result<i64, EvaluationError> {
    match expr {
        Expr::Number(n) => Ok(*n),

        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let lhs = evaluate(left)?;
            let rhs = evaluate(right)?;

            match operator {
                Token::Plus => match lhs.checked_add(rhs) {
                    Some(val) => Ok(val),
                    None => Err(EvaluationError::Overflow),
                },
                Token::Minus => match lhs.checked_sub(rhs) {
                    Some(val) => Ok(val),
                    None => Err(EvaluationError::Overflow),
                },
                Token::Multiply => match lhs.checked_mul(rhs) {
                    Some(val) => Ok(val),
                    None => Err(EvaluationError::Overflow),
                },
                Token::Divide => {
                    if rhs == 0 {
                        return Err(EvaluationError::DivisionByZero);
                    }

                    match lhs.checked_div(rhs) {
                        Some(val) => Ok(val),
                        None => Err(EvaluationError::Overflow),
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Expr;
    use crate::token::Token;

    fn number(n: i64) -> Expr {
        Expr::Number(n)
    }

    fn binary(left: Expr, operator: Token, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    // BASIC ARITHMETIC

    #[test]
    fn evaluate_number() {
        assert_eq!(evaluate(&number(42)).unwrap(), 42);
    }

    #[test]
    fn addition() {
        let expr = binary(number(10), Token::Plus, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 15);
    }

    #[test]
    fn subtraction() {
        let expr = binary(number(10), Token::Minus, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 5);
    }

    #[test]
    fn multiplication() {
        let expr = binary(number(10), Token::Multiply, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 50);
    }

    #[test]
    fn division() {
        let expr = binary(number(20), Token::Divide, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 4);
    }

    // INTEGER DIVISION

    #[test]
    fn integer_division_truncates() {
        let expr = binary(number(7), Token::Divide, number(2));
        assert_eq!(evaluate(&expr).unwrap(), 3);
    }

    // NEGATIVE VALUES
    // These construct AST nodes directly.
    // Your lexer does not support unary minus yet.

    #[test]
    fn negative_result() {
        let expr = binary(number(3), Token::Minus, number(8));
        assert_eq!(evaluate(&expr).unwrap(), -5);
    }

    #[test]
    fn negative_operands() {
        let expr = binary(number(-5), Token::Multiply, number(3));
        assert_eq!(evaluate(&expr).unwrap(), -15);
    }

    // NESTED EXPRESSIONS

    #[test]
    fn nested_addition() {
        let expr = binary(
            binary(number(1), Token::Plus, number(2)),
            Token::Plus,
            number(3),
        );

        assert_eq!(evaluate(&expr).unwrap(), 6);
    }

    #[test]
    fn nested_precedence() {
        let expr = binary(
            number(1),
            Token::Plus,
            binary(number(2), Token::Multiply, number(3)),
        );

        assert_eq!(evaluate(&expr).unwrap(), 7);
    }

    #[test]
    fn deeply_nested_expression() {
        let expr = binary(
            binary(number(1), Token::Plus, number(2)),
            Token::Minus,
            binary(
                number(1),
                Token::Multiply,
                binary(number(4), Token::Divide, number(2)),
            ),
        );

        assert_eq!(evaluate(&expr).unwrap(), 1);
    }

    // DIVISION ERRORS

    #[test]
    fn division_by_zero() {
        let expr = binary(number(10), Token::Divide, number(0));

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn nested_division_by_zero() {
        let expr = binary(
            number(1),
            Token::Divide,
            binary(number(2), Token::Minus, number(2)),
        );

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    // OVERFLOW

    #[test]
    fn addition_overflow() {
        let expr = binary(number(i64::MAX), Token::Plus, number(1));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn subtraction_overflow() {
        let expr = binary(number(i64::MIN), Token::Minus, number(1));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn multiplication_overflow() {
        let expr = binary(number(i64::MAX), Token::Multiply, number(2));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn division_overflow() {
        let expr = binary(number(i64::MIN), Token::Divide, number(-1));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }
}
