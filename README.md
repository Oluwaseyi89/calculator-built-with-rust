# Calculator Built with Rust 🧮

A powerful, feature-rich calculator built in Rust with memory functionality and support for complex mathematical expressions.

![Rust 1.70+](https://img.shields.io/badge/Rust-1.70+-orange)
![License MIT](https://img.shields.io/badge/License-MIT-blue)

## ✨ Features

- 🧮 **Advanced Arithmetic**: Support for +, -, *, /, % (modulo), and ^ (power)
- 🔢 **Complex Expressions**: Full operator precedence and parentheses support
- 💾 **Memory Functions**: Store, recall, and clear calculation results
- 🔍 **Smart Parsing**: Handles whitespace and validates expressions
- 🚀 **High Performance**: Built with Rust for maximum efficiency
- 🧪 **Comprehensive Testing**: Extensive test suite with 90%+ coverage

## 🚀 Quick Start

### Prerequisites

- Rust 1.70 or later
- Cargo package manager


## Installation

```bash 
    # Clone the repository
    git clone https://github.com/Oluwaseyi89/calculator-built-with-rust.git
    cd calculator-built-with-rust

    # Build the project
    cargo build --release

    # Run the calculator
    cargo run
```

## Usage Examples

```bash
    # Basic arithmetic
    > 5 + 3 * 2
    ✅ 5 + 3 * 2 = 11

    # Parentheses and precedence
    > (5 + 3) * 2
    ✅ (5 + 3) * 2 = 16

    # Power operations
    > 2 ^ 8
    ✅ 2 ^ 8 = 256

    # Memory operations
    > store 42
    💾 Stored: 42
    > recall
    📝 Memory: 42
    > clear
    ✅ Memory cleared
```

## 📁 Project Structure

```
    rust_calculator/
    ├── Cargo.toml
    ├── src/
    │   ├── main.rs          # CLI interface and main loop
    │   ├── calculator.rs    # Core calculation engine
    │   └── memory.rs        # Memory storage functionality
    ├── tests/
    │   └── calculator_test.rs # Integration tests
    └── README.md
```

## 🔧 Core Components

### Calculator Engine (calculator.rs)

The heart of the application featuring:

- Token-based parsing with proper error handling
- Shunting-yard algorithm for expression evaluation
- Operator precedence handling (PEMDAS rules)
- Float precision for accurate calculations

```rust
    let calculator = Calculator::new();
    calculator.calculate("(2 + 3) * 4 ^ 2"); // Returns Ok(80.0)
```
### Memory System (memory.rs)

Persistent storage for calculation results:

```rust
    let mut memory = Memory::new();
    memory.store(42.0);      // Store value
    memory.recall();         // Returns Some(42.0)
    memory.clear();          // Clear stored value
```

## 🎯 Supported Operations

| Operation      | Symbol | Example   | Result |
|----------------|--------|-----------|--------|
| Addition       | +      | 5 + 3     | 8      |
| Subtraction    | -      | 10 - 4    | 6      |
| Multiplication | *      | 6 * 7     | 42     |
| Division       | /      | 15 / 3    | 5      |
| Modulo         | %      | 10 % 3    | 1      |
| Power          | ^      | 2 ^ 3     | 8      |
| Parentheses    | ( )    | (2+3)*4   | 20     |


## 🧪 Testing

The project includes comprehensive tests:

```bash
    # Run all tests
    cargo test

    # Run specific test categories
    cargo test test_addition
    cargo test test_precedence

    # Run with detailed output
    cargo test -- --nocapture
```

### Test Coverage Includes:

- ✅ Basic arithmetic operations
- ✅ Operator precedence
- ✅ Parentheses handling
- ✅ Error conditions
- ✅ Floating-point calculations
- ✅ Memory operations


## 🔍 Error Handling

The calculator provides clear error messages:

```bash
    > 5 / 0
    ❌ Error: Division by zero

    > 2 + 
    ❌ Error: Not enough operands

    > 2 @ 3
    ❌ Error: Unknown character: @

    > + 2 3
    ❌ Error: Expression cannot start with an operator
```

## 🛠️ Development

Building from Source

```bash
    # Debug build
    cargo build

    # Release build (optimized)
    cargo build --release

    # Check for compilation errors
    cargo check
```

## Adding New Features

### Add new operators in `calculator.rs`:
- Update `Token` enum
- Add to `tokenize()` method
- Implement in `apply_operator()`
- Set precedence in `precedence()`

### Extend memory features in `memory.rs`:
- Add multiple memory slots
- Implement memory operations

## 📊 Performance

The calculator leverages Rust's performance characteristics:
- Zero-cost abstractions for parsing
- Efficient memory management with the borrow checker
- Fast execution of complex expressions