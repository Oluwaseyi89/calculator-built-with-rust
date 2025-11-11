#[derive(Debug)]
pub struct Calculator;

impl Calculator {
    pub fn new() -> Self {
        Calculator
    }
    
    pub fn calculate(&self, expression: &str) -> Result<f64, String> {
        let tokens: Vec<Token> = self.tokenize(expression)?;
        self.parse_and_evaluate(&tokens)
    }
    
    fn tokenize(&self, expression: &str) -> Result<Vec<Token>, String> {
        let mut tokens: Vec<Token> = Vec::new();
        let mut chars = expression.chars().peekable();
        
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() {
                chars.next();
                continue;
            }
            
            if c.is_digit(10) || c == '.' {
                let mut number = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_digit(10) || ch == '.' {
                        number.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(number.parse().map_err(|_| "Invalid number")?));
            } else {
                match c {
                    '+' => tokens.push(Token::Plus),
                    '-' => tokens.push(Token::Minus),
                    '*' => tokens.push(Token::Multiply),
                    '/' => tokens.push(Token::Divide),
                    '%' => tokens.push(Token::Modulo),
                    '^' => tokens.push(Token::Power),
                    '(' => tokens.push(Token::LeftParen),
                    ')' => tokens.push(Token::RightParen),
                    _ => return Err(format!("Unknown character: {}", c)),
                }
                chars.next();
            }
        }
        
        Ok(tokens)
    }
   

    fn parse_and_evaluate(&self, tokens: &[Token]) -> Result<f64, String> {
        let mut numbers = Vec::new();
        let mut operators = Vec::new();
        let mut i = 0;
    
        while i < tokens.len() {
            match tokens[i] {
                Token::Number(n) => numbers.push(n),
                Token::LeftParen => operators.push(Token::LeftParen),
                Token::RightParen => {
                    while let Some(op) = operators.pop() {
                        if op == Token::LeftParen {
                            break;
                        }
                        self.apply_operator(op, &mut numbers)?;
                    }
                }
                _ => {
                    
                    if numbers.is_empty() && operators.is_empty() {
                        return Err("Expression cannot start with an operator".to_string());
                    }

                    while let Some(top) = operators.last() {
                        if self.precedence(&tokens[i]) <= self.precedence(top) {
                            let op = operators.pop().unwrap();
                            self.apply_operator(op, &mut numbers)?;
                        } else {
                            break;
                        }
                    }
                    operators.push(tokens[i].clone());
                }
            }
            i += 1;
        }
    
        while let Some(op) = operators.pop() {
            self.apply_operator(op, &mut numbers)?;
        }
    
        if numbers.len() != 1 {
            return Err("Invalid expression".to_string());
        }
    
        Ok(numbers[0])
    }
    
    
    fn apply_operator(&self, op: Token, numbers: &mut Vec<f64>) -> Result<(), String> {
        if numbers.len() < 2 {
            return Err("Not enough operands".to_string());
        }
        
        let b = numbers.pop().unwrap();
        let a = numbers.pop().unwrap();
        
        let result = match op {
            Token::Plus => a + b,
            Token::Minus => a - b,
            Token::Multiply => a * b,
            Token::Divide => {
                if b == 0.0 {
                    return Err("Division by zero".to_string());
                }
                a / b
            }
            Token::Modulo => a % b,
            Token::Power => a.powf(b),
            _ => return Err("Invalid operator".to_string()),
        };
        
        numbers.push(result);
        Ok(())
    }
    
    fn precedence(&self, token: &Token) -> u8 {
        match token {
            Token::Plus | Token::Minus => 1,
            Token::Multiply | Token::Divide | Token::Modulo => 2,
            Token::Power => 3,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,
    Power,
    LeftParen,
    RightParen,
}