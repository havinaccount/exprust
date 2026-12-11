// token.rs

/// Custom data type for tokenization
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Token {
    /// A `Number` type containing a `i64`
    Number(i64),
    /// Type for plus operator: `+`
    Plus,
    /// Type for minus operator: `-`
    Minus,
    /// Type for product operator (multiplication): `*`
    Multiply,
    /// Type for division operator: `/`
    Divide,
    /// Type for resembling left parenthesis
    LeftParen,
    /// Type for resembling right parenthesis
    RightParen,
}

/// Errors that can occur during lexical analysis.
#[derive(Debug)]
pub enum LexerError {
    /// An unsupported character was encountered.
    ///
    /// Contains the character that caused the error.
    InvalidCharacter(char),

    /// An integer literal exceeds the range of `i64`.
    IntegerOverflow,

    /// An operator was expected but not found.
    MissingOperator,

    /// Two or more consecutive operators were encountered.
    DuplicateOperator,

    /// The input contains an opening parenthesis without a matching closing parenthesis.
    UnclosedParenthesis,

    /// A closing parenthesis was encountered without a matching opening parenthesis.
    UnexpectedClosingParenthesis,

    /// An empty pair of parentheses was encountered.
    EmptyParenthesis,

    /// The end of input was reached unexpectedly.
    UnexpectedEndOfInput,

    /// An unexpected operator was encountered.
    UnexpectedOperator,
}

/// Tokenizes an input string into a sequence of [`Token`]s.
///
/// This is the first stage of the pipeline. The input does not need to be a
/// valid expression — only a valid sequence of tokens. `"1 +"` tokenizes
/// successfully; it is [`crate::parser::parse`] that rejects it. Whitespace between tokens
/// is ignored.
///
/// # Errors
///
/// Returns a [`LexerError`] if the input contains a character that cannot
/// begin a token — for example, [`LexerError::InvalidCharacter`] on
/// something like `$` or `@`.
///
/// # Examples
///
/// ```
/// use arithlib::{tokenize, Token};
///
/// # fn main() -> Result<(), arithlib::LexerError> {
/// let tokens = tokenize("1 + 2 * (3 + 4)")?;
/// assert_eq!(tokens, vec![
///     Token::Number(1),
///     Token::Plus,
///     Token::Number(2),
///     Token::Multiply,
///     Token::LeftParen,
///     Token::Number(3),
///     Token::Plus,
///     Token::Number(4),
///     Token::RightParen,
/// ]);
/// # Ok(())
/// # }
/// ```
pub fn tokenize(input: &str) -> Result<Vec<Token>, LexerError> {
    let mut vec = Vec::<Token>::new();
    let mut string = String::with_capacity(8); // NOTE: Allocation with 8 bytes might change to 16 for less allocations
    let mut open_parentheses = 0; // A counter over the amount of open parenthesis

    for c in input.chars() {
        match c {
            '+' | '-' | '*' | '/' => {
                push_number(&mut string, &mut vec)?;

                if is_operator(vec.last()) {
                    return Err(LexerError::DuplicateOperator);
                }

                if Vec::is_empty(&vec) && matches!(c, '+' | '*' | '/') {
                    return Err(LexerError::UnexpectedOperator);
                }

                match c {
                    '+' => Vec::push(&mut vec, Token::Plus),
                    '-' => Vec::push(&mut vec, Token::Minus),
                    '*' => Vec::push(&mut vec, Token::Multiply),
                    '/' => Vec::push(&mut vec, Token::Divide),
                    _ => unreachable!(),
                } // Doing each `vec.push()` separately
            }
            '(' => {
                push_number(&mut string, &mut vec)?;

                if Option::is_some(&vec.last())
                    && !matches!(
                        vec.last(),
                        Some(
                            Token::Plus
                                | Token::Minus
                                | Token::Divide
                                | Token::Multiply
                                | Token::LeftParen
                        )
                    )
                {
                    return Err(LexerError::MissingOperator);
                }

                open_parentheses += 1;

                Vec::push(&mut vec, Token::LeftParen);
            }
            ')' => {
                push_number(&mut string, &mut vec)?;

                if open_parentheses == 0 {
                    return Err(LexerError::UnexpectedClosingParenthesis);
                }

                if matches!(
                    vec.last(),
                    Some(
                        /*Token::Number(_)
                        | */
                        Token::LeftParen
                            | Token::Plus
                            | Token::Divide
                            | Token::Minus
                            | Token::Multiply
                    )
                ) {
                    return Err(LexerError::MissingOperator);
                }

                open_parentheses -= 1;
                push_number(&mut string, &mut vec)?;
                Vec::push(&mut vec, Token::RightParen);
            }
            _ => {
                if c.is_ascii_digit() {
                    // Using compare over ASCII characters since math operations are all available in ASCII
                    if matches!(vec.last(), Some(Token::RightParen)) {
                        return Err(LexerError::MissingOperator);
                    }

                    String::push(&mut string, c);
                } else if !String::is_empty(&string) {
                    push_number(&mut string, &mut vec)?;
                } else if c.is_ascii_whitespace() {
                } else {
                    return Err(LexerError::InvalidCharacter(c));
                }
            }
        }
    }

    if open_parentheses > 0 {
        return Err(LexerError::UnclosedParenthesis);
    }

    push_number(&mut string, &mut vec)?;

    if is_operator(vec.last()) {
        return Err(LexerError::UnexpectedEndOfInput);
    }

    Ok(vec)
}

/// A wrapper for pushing the number into the `Token` storage
fn push_number(string: &mut String, vec: &mut Vec<Token>) -> Result<(), LexerError> {
    if !String::is_empty(string) {
        if is_operand(vec.last()) {
            return Err(LexerError::MissingOperator);
        }

        let parsed: i64 = string
            .parse::<i64>()
            .map_err(|_| LexerError::IntegerOverflow)?;

        Vec::push(vec, Token::Number(parsed));
        String::clear(string);
    }
    Ok(())
}

fn is_operator(token: Option<&Token>) -> bool {
    matches!(
        token,
        Some(Token::Plus | Token::Minus | Token::Multiply | Token::Divide)
    )
}

fn is_operand(token: Option<&Token>) -> bool {
    matches!(token, Some(Token::Number(_) | Token::RightParen))
}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LexerError::UnexpectedOperator => write!(f, "unexpected operator"),
            LexerError::InvalidCharacter(c) => write!(f, "unexpected character '{c}'"),
            LexerError::IntegerOverflow => write!(f, "integer overflow occurred"),
            LexerError::MissingOperator => write!(f, "missing operator"),
            LexerError::DuplicateOperator => write!(f, "duplicate operators"),
            LexerError::UnclosedParenthesis => write!(f, "unclosed parenthesis"),
            LexerError::UnexpectedEndOfInput => write!(f, "reached eof"),
            LexerError::UnexpectedClosingParenthesis => write!(f, "unexpected closing parenthesis"),
            LexerError::EmptyParenthesis => write!(f, "empty parenthesis"),
        }
    }
}

impl std::error::Error for LexerError {}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper: expect successful tokenization.
    fn tokens(input: &str) -> Vec<Token> {
        Result::unwrap(tokenize(input))
    }

    // Helper: expect tokenization to fail.
    fn rejects(input: &str) {
        assert!(
            tokenize(input).is_err(),
            "Expected an error for input: {input:?}"
        );
    }

    // ==========================================
    // 1. BASIC INPUT
    // ==========================================

    #[test]
    fn empty_input() {
        assert_eq!(tokens(""), [] as [crate::token::Token; 0]);
        assert_eq!(tokens("     "), [] as [crate::token::Token; 0]);
        assert_eq!(tokens("\t\n"), [] as [crate::token::Token; 0]);
    }

    #[test]
    fn single_number() {
        assert_eq!(tokens("0"), vec![Token::Number(0)]);
        assert_eq!(tokens("1"), vec![Token::Number(1)]);
        assert_eq!(tokens("456"), vec![Token::Number(456)]);
    }

    #[test]
    fn multiple_digits() {
        assert_eq!(tokens("123456789"), vec![Token::Number(123_456_789)]);
    }

    // ==========================================
    // 2. OPERATORS
    // ==========================================

    #[test]
    fn individual_operators() {
        assert_eq!(
            tokens("1+2"),
            vec![Token::Number(1), Token::Plus, Token::Number(2)]
        );

        assert_eq!(
            tokens("1-2"),
            vec![Token::Number(1), Token::Minus, Token::Number(2)]
        );

        assert_eq!(
            tokens("1*2"),
            vec![Token::Number(1), Token::Multiply, Token::Number(2)]
        );

        assert_eq!(
            tokens("1/2"),
            vec![Token::Number(1), Token::Divide, Token::Number(2)]
        );
    }

    #[test]
    fn multiple_operators() {
        assert_eq!(
            tokens("1+2*3-4/5"),
            vec![
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::Multiply,
                Token::Number(3),
                Token::Minus,
                Token::Number(4),
                Token::Divide,
                Token::Number(5),
            ]
        );
    }

    // ==========================================
    // 3. WHITESPACE
    // ==========================================

    #[test]
    fn whitespace_between_tokens() {
        assert_eq!(
            tokens("1 + 2"),
            vec![Token::Number(1), Token::Plus, Token::Number(2)]
        );

        assert_eq!(
            tokens("  12   *   34  "),
            vec![Token::Number(12), Token::Multiply, Token::Number(34)]
        );
    }

    #[test]
    fn whitespace_inside_expression() {
        assert_eq!(
            tokens("1 +\n2 *\t3"),
            vec![
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::Multiply,
                Token::Number(3),
            ]
        );
    }

    // ==========================================
    // 4. PARENTHESES
    // ==========================================

    #[test]
    fn simple_parentheses() {
        assert_eq!(
            tokens("(123)"),
            vec![Token::LeftParen, Token::Number(123), Token::RightParen,]
        );
    }

    #[test]
    fn expression_inside_parentheses() {
        assert_eq!(
            tokens("(1+2)"),
            vec![
                Token::LeftParen,
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::RightParen,
            ]
        );
    }

    #[test]
    fn nested_parentheses() {
        assert_eq!(
            tokens("((1+2)*3)"),
            vec![
                Token::LeftParen,
                Token::LeftParen,
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::RightParen,
                Token::Multiply,
                Token::Number(3),
                Token::RightParen,
            ]
        );
    }

    #[test]
    fn parentheses_with_whitespace() {
        assert_eq!(
            tokens("( 1 + 2 )"),
            vec![
                Token::LeftParen,
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::RightParen,
            ]
        );
    }
    #[test]
    fn adjacent_parentheses() {
        rejects("(1)(2)");
        rejects("1(2)");
        rejects("(1)2");
    }

    #[test]
    fn operators_with_whitespace() {
        rejects("1 + + 2");
        rejects("1 * / 2");
        rejects("1 -  * 2");
    }

    // ==========================================
    // 5. INTEGER BOUNDARIES
    // ==========================================

    #[test]
    fn maximum_i64() {
        assert_eq!(tokens("9223372036854775807"), vec![Token::Number(i64::MAX)]);
    }

    #[test]
    fn integer_overflow() {
        rejects("9223372036854775808");
    }

    // ==========================================
    // 6. INVALID CHARACTERS
    // ==========================================

    #[test]
    fn invalid_characters() {
        rejects("1+a");
        rejects("1@2");
        rejects("1.5");
        rejects("abc");
    }

    // ==========================================
    // 7. MISSING OPERATORS
    // ==========================================

    #[test]
    fn missing_operator() {
        rejects("12 34");
        rejects("1 2");
        rejects("1(2)");
        rejects("(1)2");
        rejects("1  (2)");
    }

    // ==========================================
    // 8. DUPLICATE OPERATORS
    // ==========================================

    #[test]
    fn duplicate_operators() {
        rejects("1++2");
        rejects("1--2");
        rejects("1**2");
        rejects("1//2");
        rejects("1+*2");
        rejects("1/-2");
    }

    // ==========================================
    // 9. PARENTHESES ERRORS
    // ==========================================

    #[test]
    fn unexpected_closing_parenthesis() {
        rejects(")");
        rejects("1+2)");
        rejects("((1+2)) )");
    }

    #[test]
    fn unclosed_parenthesis() {
        rejects("(1+2");
        rejects("((1+2)");
        rejects("1+(2*3");
    }

    #[test]
    fn empty_parentheses() {
        rejects("()");
        rejects("(   )");
        rejects("1+()");
        rejects("(())");
    }

    // ==========================================
    // 10. INCOMPLETE EXPRESSIONS
    // ==========================================

    #[test]
    fn trailing_operator() {
        rejects("1+");
        rejects("123-");
        rejects("456*");
        rejects("789/");
    }

    #[test]
    fn leading_operator() {
        rejects("+1");
        rejects("*2");
        rejects("/3");
    }

    #[test]
    fn operator_before_closing_parenthesis() {
        rejects("(1+)");
        rejects("(1*)");
        rejects("(1/ )");
    }
}
