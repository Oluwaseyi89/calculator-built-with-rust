use std::io;
mod calculator;
mod memory; 

use calculator::Calculator;
use memory::Memory; 

fn main() {
    println!("🚀 Advanced Rust Calculator with Memory");
    println!("========================================");
    println!("Supports: +, -, *, /, %, ^, ( )");
    println!("Memory commands: store, recall, clear");
    println!("Type 'quit' to exit\n");
    
    let calculator: Calculator = Calculator::new();
    let mut memory: Memory = Memory::new();  
    
    loop {
        println!("Enter expression or memory command:");
        
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
            
        let input = input.trim();
        
        if input == "quit" {
            println!("Goodbye! 👋");
            break;
        }
        
        match input {
            "clear" => {
                memory.clear();
                println!("✅ Memory cleared");
                continue;
            }
            "recall" => {
                match memory.recall() {
                    Some(value) => println!("📝 Memory: {}", value),
                    None => println!("❌ Memory is empty"),
                }
                continue;
            }
            _ => {}
        }
        
        // Check for store command (e.g., "store 42")
        if let Some(expr) = input.strip_prefix("store ") {
            match calculator.calculate(expr) {
                Ok(result) => {
                    memory.store(result);
                    println!("💾 Stored: {}", result);
                }
                Err(e) => println!("❌ Error: {}", e),
            }
            continue;
        }
        
        match calculator.calculate(input) {
            Ok(result) => {
                println!("✅ {} = {}", input, result);
                println!("💡 Tip: Use 'store {}' to save this result", result);
            }
            Err(e) => println!("❌ Error: {}", e),
        }
    }
}
