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

use crate::{BinaryOp, Expr};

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
/// use arithlib::{parse, ParserError, evaluate, tokenize};
/// // Using `unwrap()` because the operation is guaranteed to be safe
/// fn main() -> Result<(), ParserError> {
///     let result = parse(tokenize("1 + 2 * (3 + 4)").unwrap())?;
///
///     println!("{}", evaluate(&result).unwrap());
///     Ok(())
/// }
/// ```
pub fn evaluate(expr: &Expr) -> Result<i64, EvaluationError> {
    match expr {
        Expr::Number(n) => Ok(*n),
        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let l = evaluate(left)?;
            let r = evaluate(right)?;
            match operator {
                BinaryOp::Add => l.checked_add(r).ok_or(EvaluationError::Overflow),
                BinaryOp::Sub => l.checked_sub(r).ok_or(EvaluationError::Overflow),
                BinaryOp::Mul => l.checked_mul(r).ok_or(EvaluationError::Overflow),
                BinaryOp::Div => {
                    if r == 0 {
                        return Err(EvaluationError::DivisionByZero);
                    }
                    // checked_div, not `/`, so i64::MIN / -1 reports Overflow
                    // instead of panicking in debug or wrapping in release
                    l.checked_div(r).ok_or(EvaluationError::Overflow)
                }
            }
        }
    }
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvaluationError::Overflow => write!(f, "integer overflow"),
            EvaluationError::DivisionByZero => write!(f, "division by zero"),
            EvaluationError::InvalidAST => write!(f, "invalid AST"),
        }
    }
}

impl std::error::Error for EvaluationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Expr;

    fn number(n: i64) -> Expr {
        Expr::Number(n)
    }

    fn binary(left: Expr, operator: BinaryOp, right: Expr) -> Expr {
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
        let expr = binary(number(10), BinaryOp::Add, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 15);
    }

    #[test]
    fn subtraction() {
        let expr = binary(number(10), BinaryOp::Sub, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 5);
    }

    #[test]
    fn multiplication() {
        let expr = binary(number(10), BinaryOp::Mul, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 50);
    }

    #[test]
    fn division() {
        let expr = binary(number(20), BinaryOp::Div, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 4);
    }

    // INTEGER DIVISION

    #[test]
    fn integer_division_truncates() {
        let expr = binary(number(7), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), 3);
    }

    // NEGATIVE VALUES
    // These construct AST nodes directly.
    // Your lexer does not support unary minus yet.

    #[test]
    fn negative_result() {
        let expr = binary(number(3), BinaryOp::Sub, number(8));
        assert_eq!(evaluate(&expr).unwrap(), -5);
    }

    #[test]
    fn negative_operands() {
        let expr = binary(number(-5), BinaryOp::Mul, number(3));
        assert_eq!(evaluate(&expr).unwrap(), -15);
    }

    // NESTED EXPRESSIONS

    #[test]
    fn nested_addition() {
        let expr = binary(
            binary(number(1), BinaryOp::Add, number(2)),
            BinaryOp::Add,
            number(3),
        );

        assert_eq!(evaluate(&expr).unwrap(), 6);
    }

    #[test]
    fn nested_precedence() {
        let expr = binary(
            number(1),
            BinaryOp::Add,
            binary(number(2), BinaryOp::Mul, number(3)),
        );

        assert_eq!(evaluate(&expr).unwrap(), 7);
    }

    #[test]
    fn deeply_nested_expression() {
        let expr = binary(
            binary(number(1), BinaryOp::Add, number(2)),
            BinaryOp::Sub,
            binary(
                number(1),
                BinaryOp::Mul,
                binary(number(4), BinaryOp::Div, number(2)),
            ),
        );

        assert_eq!(evaluate(&expr).unwrap(), 1);
    }

    // DIVISION ERRORS

    #[test]
    fn division_by_zero() {
        let expr = binary(number(10), BinaryOp::Div, number(0));

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn nested_division_by_zero() {
        let expr = binary(
            number(1),
            BinaryOp::Div,
            binary(number(2), BinaryOp::Sub, number(2)),
        );

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    // OVERFLOW

    #[test]
    fn addition_overflow() {
        let expr = binary(number(i64::MAX), BinaryOp::Add, number(1));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn subtraction_overflow() {
        let expr = binary(number(i64::MIN), BinaryOp::Sub, number(1));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn multiplication_overflow() {
        let expr = binary(number(i64::MAX), BinaryOp::Mul, number(2));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn division_overflow() {
        let expr = binary(number(i64::MIN), BinaryOp::Div, number(-1));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }
}
