/// Custom error types for Evaluation Errors
#[derive(Debug)]
pub enum EvaluationError {
    /// Division on zero after evaluation
    DivisionByZero,
    /// The result is bigger than `i64` limits
    Overflow,
}

use crate::{BinaryOp, Expr};

/// Evaluates an AST and returns its integer result.
///
/// The AST is assumed to be well-formed. This function does not validate
/// structure beyond what the type system enforces — malformed `Expr` values
/// constructed by hand rather than by [`crate::parser::parse`] may produce surprising
/// results.
///
/// # Errors
///
/// Returns [`EvaluationError::Overflow`] if any intermediate arithmetic
/// operation exceeds the range of `i64`, or
/// [`EvaluationError::DivisionByZero`] if a division has a zero divisor.
///
/// # Examples
///
/// Evaluating a valid AST:
///
/// ```
/// use arithlib::{parse, tokenize, evaluate};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let ast = parse(tokenize("1 + 2 * (3 + 4)")?)?;
/// assert_eq!(evaluate(&ast)?, 15);
/// # Ok(())
/// # }
/// ```
pub fn evaluate(expr: &Expr) -> Result<i64, EvaluationError> {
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
                BinaryOp::Add => lhs.checked_add(rhs).ok_or(EvaluationError::Overflow),
                BinaryOp::Sub => lhs.checked_sub(rhs).ok_or(EvaluationError::Overflow),
                BinaryOp::Mul => lhs.checked_mul(rhs).ok_or(EvaluationError::Overflow),
                BinaryOp::Div => {
                    if rhs == 0 {
                        return Err(EvaluationError::DivisionByZero);
                    }
                    // checked_div, not `/`, so i64::MIN / -1 reports Overflow
                    // instead of panicking in debug or wrapping in release
                    lhs.checked_div(rhs).ok_or(EvaluationError::Overflow)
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
