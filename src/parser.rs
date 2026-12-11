// parser.rs

use crate::token::Token;

/// A binary arithmetic operator.
///
/// `BinaryOp` is what [`Expr::Binary`] holds in its `op` field. Unlike
/// [`Token`](crate::Token), which also represents numbers and parentheses,
/// a `BinaryOp` value can only ever be one of the four arithmetic operators —
/// so an AST built with this type cannot contain an invalid operator.
///
/// # Examples
///
/// ```
/// use arithlib::BinaryOp;
///
/// let op = BinaryOp::Add;
/// assert_eq!(op, BinaryOp::Add);
/// assert_ne!(op, BinaryOp::Mul);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// Addition (`+`).
    Add,

    /// Subtraction (`-`).
    Sub,

    /// Multiplication (`*`).
    Mul,

    /// Division (`/`).
    ///
    /// Integer division truncates toward zero, and division by zero is
    /// reported as [`EvaluationError::DivisionByZero`](crate::EvaluationError::DivisionByZero)
    /// rather than panicking.
    Div,
}
/// An expression consisting of two operands and a binary operator.
///
/// The operands are evaluated according to the operator's semantics.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Expr {
    /// An integer literal.
    Number(i64),

    /// A binary operation between two expressions.
    Binary {
        /// The left-hand operand.
        left: Box<Expr>,

        /// The operator applied to both operands.
        operator: BinaryOp,

        /// The right-hand operand.
        right: Box<Expr>,
    },
}

/// Errors that can occur while parsing an expression.
#[derive(Debug)]
pub enum ParserError {
    /// The token stream ended before the expression was complete.
    UnexpectedEnd,

    /// An opening parenthesis has no matching closing parenthesis.
    MissingClosingParenthesis,

    /// An unexpected token was encountered during parsing.
    UnexpectedToken(Token),
}
pub(crate) struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl BinaryOp {
    fn from_token(tok: &Token) -> Option<Self> {
        match tok {
            Token::Plus => Some(BinaryOp::Add),
            Token::Minus => Some(BinaryOp::Sub),
            Token::Multiply => Some(BinaryOp::Mul),
            Token::Divide => Some(BinaryOp::Div),
            _ => None,
        }
    }
}

impl Parser {
    pub(crate) fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }
    fn advance(&mut self) -> Option<Token> {
        let expr = Parser::peek(self)?;
        let cloned_token: Token = Clone::clone(expr);

        self.position += 1;

        Some(cloned_token)
    }

    fn parse_factor(&mut self) -> Result<Expr, ParserError> {
        let token = Option::ok_or(Parser::advance(self), ParserError::UnexpectedEnd)?;

        match token {
            Token::Number(value) => Ok(Expr::Number(value)),
            Token::LeftParen => {
                let expr = Parser::parse_expression(self)?;

                match Parser::advance(self) {
                    Some(Token::RightParen) => Ok(expr),
                    _ => Err(ParserError::MissingClosingParenthesis),
                }
            }
            _ => {
                let peeked = match self.peek() {
                    Some(tok) => tok.clone(),
                    None => return Err(ParserError::UnexpectedEnd),
                };

                Err(ParserError::UnexpectedToken(peeked))
            }
        }
    }

    fn parse_expression(&mut self) -> Result<Expr, ParserError> {
        let mut left = self.parse_term()?;

        while let Some(op) = self.peek().and_then(BinaryOp::from_token) {
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, ParserError> {
        let mut left = self.parse_factor()?;

        while let Some(op) = self.peek().and_then(BinaryOp::from_token) {
            // only Mul/Div belong at the term level
            if !matches!(op, BinaryOp::Mul | BinaryOp::Div) {
                break;
            }
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }
}

/// Parses a token stream into an expression tree.
///
/// Consumes the provided tokens, parses an expression, and verifies that
/// the entire token stream has been consumed.
///
/// The resulting expression tree preserves operator precedence and
/// left associativity.
///
/// # Arguments
///
/// * `tokens` - The tokens representing the expression to parse.
///
/// # Returns
///
/// Returns an [`Expr`] representing the parsed expression.
///
/// # Errors
///
/// Returns [`ParserError::UnexpectedEnd`] if the token stream ends
/// before the expression is complete.
///
/// Returns [`ParserError::MissingClosingParenthesis`] if an opening
/// parenthesis has no matching closing parenthesis.
///
/// Returns [`ParserError::UnexpectedToken`] if the token stream contains
/// an invalid token or contains unconsumed tokens after parsing.
///
/// # Examples
///
/// ```
/// use arithlib::{parse, tokenize};
///
/// let tokens = tokenize("1 + 2 * 3").unwrap();
/// let expr = parse(tokens).unwrap();
/// ```
pub fn parse(tokens: Vec<Token>) -> Result<Expr, ParserError> {
    let mut parser = Parser::new(tokens);
    let expr = Parser::parse_expression(&mut parser)?;

    if parser.position != Vec::len(&parser.tokens) {
        let peeked = match parser.peek() {
            Some(tok) => tok.clone(),
            None => return Err(ParserError::UnexpectedEnd),
        };

        return Err(ParserError::UnexpectedToken(peeked));
    }

    Ok(expr)
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::UnexpectedToken(t) => write!(f, "unexpected token: {t:?}"),
            ParserError::UnexpectedEnd => write!(f, "unexpected end of input"),
            ParserError::MissingClosingParenthesis => write!(f, "unmatched parenthesis"),
            // ... one arm per variant — replace these with your real ones
        }
    }
}

impl std::error::Error for ParserError {}
// Some tests have issues with tokenize, mostly parenthesis tests, So we inlined the tokens
#[cfg(test)]
mod tests {
    use super::*;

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

    fn test_parse(input: &str) -> Result<Expr, ParserError> {
        let tokens = match crate::tokenize(input) {
            Ok(tokens) => tokens,
            Err(err) => panic!("Lexer rejected parser test input: {err:?}"),
        };

        parse(tokens)
    }

    // BASIC EXPRESSIONS

    #[test]
    fn single_number() {
        assert_eq!(test_parse("123").unwrap(), number(123));
    }

    #[test]
    fn addition() {
        assert_eq!(
            test_parse("1 + 2").unwrap(),
            binary(number(1), BinaryOp::Add, number(2))
        );
    }

    #[test]
    fn subtraction() {
        assert_eq!(
            test_parse("5 - 3").unwrap(),
            binary(number(5), BinaryOp::Sub, number(3))
        );
    }

    // OPERATOR PRECEDENCE

    #[test]
    fn multiplication_precedence() {
        assert_eq!(
            test_parse("1 + 2 * 3").unwrap(),
            binary(
                number(1),
                BinaryOp::Add,
                binary(number(2), BinaryOp::Mul, number(3))
            )
        );
    }

    #[test]
    fn division_precedence() {
        assert_eq!(
            test_parse("10 - 8 / 2").unwrap(),
            binary(
                number(10),
                BinaryOp::Sub,
                binary(number(8), BinaryOp::Div, number(2))
            )
        );
    }

    #[test]
    fn complex_precedence() {
        assert_eq!(
            test_parse("1 + 2 - 3 * 4 / 2").unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Sub,
                binary(
                    binary(number(3), BinaryOp::Mul, number(4)),
                    BinaryOp::Div,
                    number(2)
                )
            )
        );
    }

    // ASSOCIATIVITY

    #[test]
    fn addition_is_left_associative() {
        assert_eq!(
            test_parse("1 + 2 + 3").unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Add,
                number(3)
            )
        );
    }

    #[test]
    fn subtraction_is_left_associative() {
        assert_eq!(
            test_parse("10 - 5 - 2").unwrap(),
            binary(
                binary(number(10), BinaryOp::Sub, number(5)),
                BinaryOp::Sub,
                number(2)
            )
        );
    }

    #[test]
    fn multiplication_is_left_associative() {
        assert_eq!(
            test_parse("2 * 3 * 4").unwrap(),
            binary(
                binary(number(2), BinaryOp::Mul, number(3)),
                BinaryOp::Mul,
                number(4)
            )
        );
    }

    #[test]
    fn division_is_left_associative() {
        assert_eq!(
            test_parse("20 / 5 / 2").unwrap(),
            binary(
                binary(number(20), BinaryOp::Div, number(5)),
                BinaryOp::Div,
                number(2)
            )
        );
    }

    // PARENTHESES

    #[test]
    fn simple_parentheses() {
        assert_eq!(test_parse("(123)").unwrap(), number(123));
    }

    #[test]
    fn parentheses_override_precedence() {
        assert_eq!(
            test_parse("(1 + 2) * 3").unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Mul,
                number(3)
            )
        );
    }

    #[test]
    fn nested_parentheses() {
        assert_eq!(
            test_parse("((1 + 2) * (3 + 4))").unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Mul,
                binary(number(3), BinaryOp::Add, number(4))
            )
        );
    }

    // INVALID INPUT

    #[test]
    fn empty_input() {
        assert!(matches!(test_parse(""), Err(ParserError::UnexpectedEnd)));
    }

    #[test]
    fn trailing_operator() {
        let result = parse(vec![Token::Number(1), Token::Plus]); //"1 +"

        assert!(matches!(result, Err(ParserError::UnexpectedEnd)));
    }

    #[test]
    fn missing_closing_parenthesis() {
        let result = parse(vec![
            Token::LeftParen,
            Token::Number(1),
            Token::Plus,
            Token::Number(2),
        ]);

        assert!(matches!(
            result,
            Err(ParserError::MissingClosingParenthesis)
        ));
    }

    #[test]
    fn unexpected_closing_parenthesis() {
        let result = parse(vec![
            Token::Number(1),
            Token::Plus,
            Token::Number(2),
            Token::RightParen,
        ]); // 1 + 2)

        assert!(matches!(result, Err(ParserError::UnexpectedToken(_))));
    }

    #[test]
    fn empty_parentheses() {
        let tokens = vec![Token::LeftParen, Token::RightParen];

        let result = parse(tokens);

        assert!(matches!(result, Err(ParserError::UnexpectedEnd)));
    }

    #[test]
    fn unconsumed_tokens() {
        let tokens = vec![
            Token::Number(1),
            Token::Plus,
            Token::Number(2),
            Token::Number(3),
        ];

        assert!(matches!(
            parse(tokens),
            Err(ParserError::UnexpectedToken(_))
        ));
    }
}
