use calculator_built_with_rust::calculator::Calculator;

#[test]
fn test_addition() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("1 + 2").unwrap(), 3.0);
}

#[test]
fn test_subtraction() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("5 - 3").unwrap(), 2.0);
}

#[test]
fn test_multiplication() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("4 * 2").unwrap(), 8.0);
}

#[test]
fn test_division() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("10 / 2").unwrap(), 5.0);
}

#[test]
fn test_modulo() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("10 % 3").unwrap(), 1.0);
}

#[test]
fn test_power() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("2 ^ 3").unwrap(), 8.0);
}

#[test]
fn test_precedence() {
    let calc = Calculator::new();
    // 2 + 3 * 4 = 2 + 12
    assert_eq!(calc.calculate("2 + 3 * 4").unwrap(), 14.0);
}

#[test]
fn test_parentheses() {
    let calc = Calculator::new();
    // (2 + 3) * 4 = 5 * 4
    assert_eq!(calc.calculate("(2 + 3) * 4").unwrap(), 20.0);
}

#[test]
fn test_nested_parentheses() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("((2 + 3) * (4 - 1))").unwrap(), 15.0);
}

#[test]
fn test_whitespace_handling() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("  3   +   4 ").unwrap(), 7.0);
}

#[test]
fn test_float_numbers() {
    let calc = Calculator::new();
    assert_eq!(calc.calculate("3.5 + 2.1").unwrap(), 5.6);
}

#[test]
fn test_invalid_character() {
    let calc = Calculator::new();
    assert!(calc.calculate("2 + @").is_err());
}

#[test]
fn test_division_by_zero() {
    let calc = Calculator::new();
    assert!(calc.calculate("10 / 0").is_err());
}

#[test]
fn test_invalid_expression() {
    let calc = Calculator::new();
    // Missing operand
    assert!(calc.calculate("+ 2 3").is_err());
}
