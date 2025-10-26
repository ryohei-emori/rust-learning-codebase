// Chapter 1: Rust Basics
// This chapter covers fundamental Rust syntax and concepts including:
// - Variables and mutability
// - Data types
// - Functions
// - Control flow
// - Basic input/output

use crate::{ChapterDemo, utils::*};

pub struct Chapter01;

impl ChapterDemo for Chapter01 {
    fn run_demo(&self) {
        print_section_header("Chapter 1: Rust Basics");
        println!("Learning fundamental Rust syntax and concepts");
        
        // Run all demonstrations
        demo_variables_and_mutability();
        demo_data_types();
        demo_functions();
        demo_control_flow();
        demo_basic_io();
        
        print_section_header("Chapter 1 Complete!");
        println!("You've learned the fundamental building blocks of Rust programming.");
        println!("Next: Chapter 2 will cover Rust's unique ownership system.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Rust Basics"
    }
    
    fn get_description(&self) -> &str {
        "Fundamental Rust syntax and concepts including variables, data types, functions, and control flow"
    }
    
    fn get_chapter_number(&self) -> u8 {
        1
    }
}

/// Demonstrates variables, mutability, and shadowing
fn demo_variables_and_mutability() {
    print_subsection_header("Variables and Mutability");
    
    print_code_explanation(
        "In Rust, variables are immutable by default. You must explicitly use 'mut' to make them mutable.\n\
        Rust also supports 'shadowing' - declaring a new variable with the same name."
    );
    
    // Immutable variable
    let x = 5;
    println!("Immutable variable x: {}", x);
    
    // Mutable variable
    let mut y = 10;
    println!("Mutable variable y before change: {}", y);
    y = 15;
    println!("Mutable variable y after change: {}", y);
    
    // Shadowing - creating a new variable with the same name
    let z = 20;
    println!("First z: {}", z);
    let z = z * 2; // This shadows the previous z
    println!("Shadowed z: {}", z);
    let z = "Now I'm a string!"; // Different type through shadowing
    println!("Shadowed z with different type: {}", z);
    
    // Constants
    const MAX_POINTS: u32 = 100_000;
    println!("Constant MAX_POINTS: {}", MAX_POINTS);
    
    print_expected_output(
        "Immutable variable x: 5\n\
        Mutable variable y before change: 10\n\
        Mutable variable y after change: 15\n\
        First z: 20\n\
        Shadowed z: 40\n\
        Shadowed z with different type: Now I'm a string!\n\
        Constant MAX_POINTS: 100000"
    );
}

/// Demonstrates Rust's data types
fn demo_data_types() {
    print_subsection_header("Data Types");
    
    print_code_explanation(
        "Rust is statically typed and has several built-in data types:\n\
        - Scalar types: integers, floating-point, booleans, characters\n\
        - Compound types: tuples, arrays"
    );
    
    // Integer types
    let decimal = 98_222;
    let hex = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte = b'A';
    
    println!("Integer types:");
    println!("  Decimal: {}", decimal);
    println!("  Hex: {}", hex);
    println!("  Octal: {}", octal);
    println!("  Binary: {}", binary);
    println!("  Byte: {}", byte);
    
    // Floating-point types
    let float1 = 2.0; // f64 by default
    let float2: f32 = 3.0; // f32 explicitly
    println!("\nFloating-point types:");
    println!("  f64: {}", float1);
    println!("  f32: {}", float2);
    
    // Boolean type
    let is_rust_awesome = true;
    let is_learning_fun: bool = true;
    println!("\nBoolean types:");
    println!("  is_rust_awesome: {}", is_rust_awesome);
    println!("  is_learning_fun: {}", is_learning_fun);
    
    // Character type
    let letter = 'R';
    let emoji = '🦀';
    println!("\nCharacter types:");
    println!("  letter: {}", letter);
    println!("  emoji: {}", emoji);
    
    // Tuple type
    let tuple: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tuple; // Destructuring
    println!("\nTuple:");
    println!("  Full tuple: {:?}", tuple);
    println!("  Destructured - x: {}, y: {}, z: {}", x, y, z);
    println!("  Access by index - first: {}", tuple.0);
    
    // Array type
    let array = [1, 2, 3, 4, 5];
    let months = ["January", "February", "March", "April", "May"];
    let zeros = [0; 5]; // Array of 5 zeros
    
    println!("\nArrays:");
    println!("  Numbers: {:?}", array);
    println!("  Months: {:?}", months);
    println!("  Zeros: {:?}", zeros);
    println!("  First element: {}", array[0]);
    println!("  Array length: {}", array.len());
}

/// Demonstrates function definitions and usage
fn demo_functions() {
    print_subsection_header("Functions");
    
    print_code_explanation(
        "Functions in Rust are defined with 'fn' keyword.\n\
        - Parameters must have type annotations\n\
        - Return type is specified with '->'\n\
        - The last expression is returned (no semicolon)\n\
        - Use 'return' keyword for early returns"
    );
    
    println!("Calling various functions:");
    
    // Function with no parameters or return value
    greet();
    
    // Function with parameters
    greet_person("Alice");
    
    // Function with return value
    let sum = add_numbers(5, 3);
    println!("5 + 3 = {}", sum);
    
    // Function with multiple parameters and return value
    let result = calculate(10, 5);
    println!("Calculation result: {}", result);
    
    // Function demonstrating expressions vs statements
    let value = expression_example();
    println!("Expression example returned: {}", value);
}

// Helper functions for the demo
fn greet() {
    println!("  Hello from a function!");
}

fn greet_person(name: &str) {
    println!("  Hello, {}!", name);
}

fn add_numbers(a: i32, b: i32) -> i32 {
    a + b // No semicolon - this is an expression that returns the value
}

fn calculate(x: i32, y: i32) -> i32 {
    let result = x * 2 + y;
    result // Return the result
}

fn expression_example() -> i32 {
    let x = 5;
    
    // This is an expression block that returns a value
    let y = {
        let inner = x * 2;
        inner + 1 // No semicolon - this value is returned from the block
    };
    
    y // Return y
}

/// Demonstrates control flow constructs
fn demo_control_flow() {
    print_subsection_header("Control Flow");
    
    print_code_explanation(
        "Rust provides several control flow constructs:\n\
        - if/else expressions\n\
        - loop, while, and for loops\n\
        - match expressions (pattern matching)"
    );
    
    // if expressions
    println!("If expressions:");
    let number = 6;
    if number % 4 == 0 {
        println!("  {} is divisible by 4", number);
    } else if number % 3 == 0 {
        println!("  {} is divisible by 3", number);
    } else if number % 2 == 0 {
        println!("  {} is divisible by 2", number);
    } else {
        println!("  {} is not divisible by 4, 3, or 2", number);
    }
    
    // if in a let statement
    let condition = true;
    let value = if condition { 5 } else { 6 };
    println!("  Conditional value: {}", value);
    
    // Loops
    println!("\nLoops:");
    
    // loop with break
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 3 {
            break counter * 2; // Return a value from loop
        }
    };
    println!("  Loop result: {}", result);
    
    // while loop
    let mut number = 3;
    print!("  While countdown: ");
    while number != 0 {
        print!("{} ", number);
        number -= 1;
    }
    println!("Go!");
    
    // for loop with range
    print!("  For loop (1 to 3): ");
    for i in 1..=3 {
        print!("{} ", i);
    }
    println!();
    
    // for loop with array
    let array = [10, 20, 30, 40, 50];
    print!("  For loop over array: ");
    for element in array {
        print!("{} ", element);
    }
    println!();
    
    // match expression
    println!("\nMatch expressions:");
    let dice_roll = 4;
    match dice_roll {
        1 => println!("  Rolled a 1 - try again!"),
        2 | 3 => println!("  Rolled {} - not bad", dice_roll),
        4..=6 => println!("  Rolled {} - good roll!", dice_roll),
        _ => println!("  Invalid dice roll: {}", dice_roll),
    }
}

/// Demonstrates basic input/output operations
fn demo_basic_io() {
    print_subsection_header("Basic Input/Output");
    
    print_code_explanation(
        "Rust provides macros for input/output:\n\
        - println! for printing with newline\n\
        - print! for printing without newline\n\
        - format! for creating formatted strings\n\
        - std::io for reading input (demonstrated conceptually)"
    );
    
    // Different ways to print
    println!("Different printing methods:");
    println!("  Simple message");
    println!("  With variable: {}", 42);
    println!("  Multiple variables: {} and {}", "Hello", "World");
    println!("  Named parameters: {name} is {age} years old", name="Bob", age=25);
    
    // Formatting
    let pi = 3.14159;
    println!("  Formatted number: {:.2}", pi); // 2 decimal places
    println!("  Debug format: {:?}", [1, 2, 3]);
    
    // Creating formatted strings
    let formatted = format!("The answer is {}", 42);
    println!("  Formatted string: {}", formatted);
    
    // Note about input (we won't actually read input in this demo)
    println!("\nNote: Input reading with std::io::stdin() is available but not");
    println!("demonstrated here to keep the demo non-interactive.");
    println!("Example: let mut input = String::new();");
    println!("         std::io::stdin().read_line(&mut input).expect(\"Failed to read\");");
}