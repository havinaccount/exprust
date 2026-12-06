#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Number(i64),
    Plus,
    Minus,
    Multiply,
    Divide,
    LeftParen,
    RightParen,
}

#[allow(dead_code)]
#[derive(Debug)]
pub(crate) enum LexerError {
    InvalidCharacter(char),
    IntegerOverflow,
    MissingOperator,
    DuplicateOperator,
    UnclosedParenthesis,
    UnexpectedClosingParenthesis,
    EmptyParenthesis,
    UnexpectedEndOfInput,
    UnexpectedOperator,
}

pub(crate) fn tokenize(input: &str) -> Result<Vec<Token>, LexerError> {
    let mut chars = input.chars().peekable();
    let mut vec = Vec::<Token>::new();
    let mut string = String::with_capacity(8);
    let mut open_parentheses = 0;

    for c in input.chars() {
        match c {
            '+' | '-' | '*' | '/' => {
                push_number(&mut string, &mut vec)?;

                if is_operator(vec.last()) {
                    return Err(LexerError::DuplicateOperator);
                }

                if vec.is_empty() && matches!(c, '+' | '*' | '/' | '=') {
                    return Err(LexerError::UnexpectedOperator);
                }

                match c {
                    '+' => vec.push(Token::Plus),
                    '-' => vec.push(Token::Minus),
                    '*' => vec.push(Token::Multiply),
                    '/' => vec.push(Token::Divide),
                    _ => unreachable!(),
                };

                chars.next();
            }
            '(' => {
                push_number(&mut string, &mut vec)?;

                if vec.last().is_some()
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

                vec.push(Token::LeftParen);
                chars.next();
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
                vec.push(Token::RightParen);

                chars.next();
            }
            _ => {
                if c.is_ascii_digit() {
                    if matches!(vec.last(), Some(Token::RightParen)) {
                        return Err(LexerError::MissingOperator);
                    }

                    string.push(c);
                    chars.next();
                } else {
                    if !string.is_empty() {
                        push_number(&mut string, &mut vec)?;
                        continue;
                    } else if c.is_ascii_whitespace() {
                        chars.next();
                    } else {
                        return Err(LexerError::InvalidCharacter(c));
                    }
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

fn push_number(string: &mut String, vec: &mut Vec<Token>) -> Result<(), LexerError> {
    if !string.is_empty() {
        if is_operand(vec.last()) {
            return Err(LexerError::MissingOperator);
        }

        let parsed: i64 = string.parse().map_err(|_| LexerError::IntegerOverflow)?;

        vec.push(Token::Number(parsed));
        string.clear();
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

#[cfg(test)]
mod tests {
    use super::*;

    // Helper: expect successful tokenization.
    fn tokens(input: &str) -> Vec<Token> {
        tokenize(input).unwrap()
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
        assert!(tokens("").is_empty());
        assert!(tokens("   ").is_empty());
        assert!(tokens("\t\n").is_empty());
    }

    #[test]
    fn single_number() {
        assert_eq!(tokens("0"), vec![Token::Number(0)]);
        assert_eq!(tokens("1"), vec![Token::Number(1)]);
        assert_eq!(tokens("456"), vec![Token::Number(456)]);
    }

    #[test]
    fn multiple_digits() {
        assert_eq!(tokens("123456789"), vec![Token::Number(123456789)]);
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
