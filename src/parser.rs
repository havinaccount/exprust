// parser.rs

use crate::token::Token;

/// An expression consisting of two operands and a binary operator.
///
/// The operands are evaluated according to the operator's semantics.
#[allow(dead_code)]
#[derive(Debug, Eq, PartialEq)]
pub enum Expr {
    /// An integer literal.
    Number(i64),

    /// A binary operation between two expressions.
    Binary {
        /// The left-hand operand.
        left: Box<Expr>,

        /// The operator applied to both operands.
        operator: Token,

        /// The right-hand operand.
        right: Box<Expr>,
    },
}

/// Custom type for Parser errors
#[derive(Debug)]
pub enum ParserError {
    /// During parsing, the end of the expression was not recognized.
    UnexpectedEnd,
    /// One or more closing parenthesis are missing in the expression
    MissingClosingParenthesis,
    /// The given list of tokens is invalid
    UnexpectedToken,
}

pub(crate) struct Parser {
    tokens: Vec<Token>,
    position: usize,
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
        let expr = self.peek()?;
        let cloned_token: Token = expr.clone();

        self.position += 1;

        Some(cloned_token)
    }

    fn parse_factor(&mut self) -> Result<Expr, ParserError> {
        let token = self.advance().ok_or(ParserError::UnexpectedEnd)?;

        match token {
            Token::Number(value) => Ok(Expr::Number(value)),
            Token::LeftParen => {
                let expr = self.parse_expression()?;

                match self.advance() {
                    Some(Token::RightParen) => Ok(expr),
                    _ => Err(ParserError::MissingClosingParenthesis),
                }
            }
            _ => Err(ParserError::UnexpectedToken),
        }
    }

    fn parse_expression(&mut self) -> Result<Expr, ParserError> {
        let mut expr = self.parse_term()?;

        while matches!(self.peek(), Some(Token::Plus | Token::Minus)) {
            let token = self.advance().ok_or(ParserError::UnexpectedEnd)?;
            let parsed = self.parse_term()?;

            expr = Expr::Binary {
                left: Box::new(expr),
                operator: token,
                right: Box::new(parsed),
            };
        }

        Ok(expr)
    }

    fn parse_term(&mut self) -> Result<Expr, ParserError> {
        let mut expr = self.parse_factor()?;

        while matches!(self.peek(), Some(Token::Multiply | Token::Divide)) {
            let token = self.advance().ok_or(ParserError::UnexpectedEnd)?;
            let parsed = self.parse_factor()?;

            expr = Expr::Binary {
                left: Box::new(expr),
                operator: token,
                right: Box::new(parsed),
            };
        }

        Ok(expr)
    }

    pub(crate) fn parse(mut self) -> Result<Expr, ParserError> {
        let expr = self.parse_expression()?;

        if self.position != self.tokens.len() {
            return Err(ParserError::UnexpectedToken);
        }

        Ok(expr)
    }
}

// Some tests have issues with tokenize, mostly parenthesis tests, So we inlined the tokens
#[cfg(test)]
mod tests {
    use super::*;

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

    fn parse(input: &str) -> Result<Expr, ParserError> {
        let tokens = match crate::tokenize(input) {
            Ok(tokens) => tokens,
            Err(err) => panic!("Lexer rejected parser test input: {err:?}"),
        };

        Parser::new(tokens).parse()
    }

    // BASIC EXPRESSIONS

    #[test]
    fn single_number() {
        assert_eq!(parse("123").unwrap(), number(123));
    }

    #[test]
    fn addition() {
        assert_eq!(
            parse("1 + 2").unwrap(),
            binary(number(1), Token::Plus, number(2))
        );
    }

    #[test]
    fn subtraction() {
        assert_eq!(
            parse("5 - 3").unwrap(),
            binary(number(5), Token::Minus, number(3))
        );
    }

    // OPERATOR PRECEDENCE

    #[test]
    fn multiplication_precedence() {
        assert_eq!(
            parse("1 + 2 * 3").unwrap(),
            binary(
                number(1),
                Token::Plus,
                binary(number(2), Token::Multiply, number(3))
            )
        );
    }

    #[test]
    fn division_precedence() {
        assert_eq!(
            parse("10 - 8 / 2").unwrap(),
            binary(
                number(10),
                Token::Minus,
                binary(number(8), Token::Divide, number(2))
            )
        );
    }

    #[test]
    fn complex_precedence() {
        assert_eq!(
            parse("1 + 2 - 3 * 4 / 2").unwrap(),
            binary(
                binary(number(1), Token::Plus, number(2)),
                Token::Minus,
                binary(
                    binary(number(3), Token::Multiply, number(4)),
                    Token::Divide,
                    number(2)
                )
            )
        );
    }

    // ASSOCIATIVITY

    #[test]
    fn addition_is_left_associative() {
        assert_eq!(
            parse("1 + 2 + 3").unwrap(),
            binary(
                binary(number(1), Token::Plus, number(2)),
                Token::Plus,
                number(3)
            )
        );
    }

    #[test]
    fn subtraction_is_left_associative() {
        assert_eq!(
            parse("10 - 5 - 2").unwrap(),
            binary(
                binary(number(10), Token::Minus, number(5)),
                Token::Minus,
                number(2)
            )
        );
    }

    #[test]
    fn multiplication_is_left_associative() {
        assert_eq!(
            parse("2 * 3 * 4").unwrap(),
            binary(
                binary(number(2), Token::Multiply, number(3)),
                Token::Multiply,
                number(4)
            )
        );
    }

    #[test]
    fn division_is_left_associative() {
        assert_eq!(
            parse("20 / 5 / 2").unwrap(),
            binary(
                binary(number(20), Token::Divide, number(5)),
                Token::Divide,
                number(2)
            )
        );
    }

    // PARENTHESES

    #[test]
    fn simple_parentheses() {
        assert_eq!(parse("(123)").unwrap(), number(123));
    }

    #[test]
    fn parentheses_override_precedence() {
        assert_eq!(
            parse("(1 + 2) * 3").unwrap(),
            binary(
                binary(number(1), Token::Plus, number(2)),
                Token::Multiply,
                number(3)
            )
        );
    }

    #[test]
    fn nested_parentheses() {
        assert_eq!(
            parse("((1 + 2) * (3 + 4))").unwrap(),
            binary(
                binary(number(1), Token::Plus, number(2)),
                Token::Multiply,
                binary(number(3), Token::Plus, number(4))
            )
        );
    }

    // INVALID INPUT

    #[test]
    fn empty_input() {
        assert!(matches!(parse(""), Err(ParserError::UnexpectedEnd)));
    }

    #[test]
    fn trailing_operator() {
        let result = Parser::new(vec![Token::Number(1), Token::Plus]).parse(); //"1 +"

        assert!(matches!(result, Err(ParserError::UnexpectedEnd)));
    }

    #[test]
    fn missing_closing_parenthesis() {
        let result = Parser::new(vec![
            Token::LeftParen,
            Token::Number(1),
            Token::Plus,
            Token::Number(2),
        ])
        .parse();

        assert!(matches!(
            result,
            Err(ParserError::MissingClosingParenthesis)
        ));
    }

    #[test]
    fn unexpected_closing_parenthesis() {
        let result = Parser::new(vec![
            Token::Number(1),
            Token::Plus,
            Token::Number(2),
            Token::RightParen,
        ])
        .parse(); // 1 + 2)

        assert!(matches!(result, Err(ParserError::UnexpectedToken)));
    }

    #[test]
    fn empty_parentheses() {
        let tokens = vec![Token::LeftParen, Token::RightParen];

        let result = Parser::new(tokens).parse();

        assert!(matches!(result, Err(ParserError::UnexpectedToken)));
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
            Parser::new(tokens).parse(),
            Err(ParserError::UnexpectedToken)
        ));
    }
}
