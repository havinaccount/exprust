use exprust::calculate;

#[test]
fn basic_addition() {
    assert!(matches!(calculate("1 + 2"), Ok(3)));
}

#[test]
fn basic_subtraction() {
    assert!(matches!(calculate("10 - 4"), Ok(6)));
}

#[test]
fn basic_multiplication() {
    assert!(matches!(calculate("5 * 3"), Ok(15)));
}

#[test]
fn basic_division() {
    assert!(matches!(calculate("20 / 4"), Ok(5)));
}

#[test]
fn operator_precedence() {
    assert!(matches!(calculate("1 + 2 * 3"), Ok(7)));
}

#[test]
fn parentheses_override_precedence() {
    assert!(matches!(calculate("(1 + 2) * 3"), Ok(9)));
}

#[test]
fn nested_parentheses() {
    assert!(matches!(calculate("((2 + 3) * (4 - 1))"), Ok(15)));
}

#[test]
fn complex_expression() {
    assert!(matches!(calculate("1 + 2 - 1 * (4 / 2)"), Ok(1)));
}

#[test]
fn addition_is_left_associative() {
    assert!(matches!(calculate("10 + 5 + 2"), Ok(17)));
}

#[test]
fn subtraction_is_left_associative() {
    assert!(matches!(calculate("10 - 5 - 2"), Ok(3)));
}

#[test]
fn division_is_left_associative() {
    assert!(matches!(calculate("100 / 5 / 2"), Ok(10)));
}

#[test]
fn multiplication_is_left_associative() {
    assert!(matches!(calculate("2 * 3 * 4"), Ok(24)));
}

#[test]
fn integer_division() {
    assert!(matches!(calculate("7 / 2"), Ok(3)));
}

#[test]
fn whitespace_handling() {
    assert!(matches!(calculate("  10   +   20 * 2  "), Ok(50)));
}

#[test]
fn negative_result() {
    assert!(matches!(calculate("3 - 8"), Ok(-5)));
}
