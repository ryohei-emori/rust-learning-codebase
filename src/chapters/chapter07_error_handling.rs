// Chapter 7: Error Handling
// This chapter covers robust error handling patterns including:
// - Result<T, E> type for recoverable errors
// - Option<T> type for null values
// - Error propagation with ? operator
// - Custom error types
// - panic! for unrecoverable errors

use crate::{ChapterDemo, utils::*};
use std::fs::File;
use std::io::{self, Read};
use std::num::ParseIntError;
use std::fmt;
use std::error::Error;

pub struct Chapter07;

impl ChapterDemo for Chapter07 {
    fn run_demo(&self) {
        print_section_header("Chapter 7: Error Handling");
        println!("Learning robust error handling patterns in Rust");
        
        demo_result_type();
        demo_option_type();
        demo_error_propagation();
        demo_custom_errors();
        demo_panic_handling();
        demo_error_best_practices();
        
        print_section_header("Chapter 7 Complete!");
        println!("You've learned comprehensive error handling in Rust.");
        println!("Next: Chapter 8 will cover collections and iterators.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Error Handling"
    }
    
    fn get_description(&self) -> &str {
        "Robust error handling patterns including Result, Option, error propagation, and custom errors"
    }
    
    fn get_chapter_number(&self) -> u8 {
        7
    }
}

/// Demonstrates the Result<T, E> type for recoverable errors
fn demo_result_type() {
    print_subsection_header("Result Type");
    
    print_code_explanation(
        "Result<T, E> handles recoverable errors:\n\
        - Ok(T): operation succeeded with value T\n\
        - Err(E): operation failed with error E\n\
        - Forces explicit error handling\n\
        - Composable with methods like map, and_then"
    );
    
    // Basic Result usage
    println!("Basic Result operations:");
    
    let good_result = divide(10.0, 2.0);
    let bad_result = divide(10.0, 0.0);
    
    match good_result {
        Ok(value) => println!("  10.0 / 2.0 = {}", value),
        Err(error) => println!("  Error: {}", error),
    }
    
    match bad_result {
        Ok(value) => println!("  10.0 / 0.0 = {}", value),
        Err(error) => println!("  Error: {}", error),
    }
    
    // Result methods
    println!("\nResult methods:");
    
    let numbers = vec!["42", "not_a_number", "123", ""];
    
    for num_str in numbers {
        let result = parse_number(num_str);
        
        // Using unwrap_or for default values
        let value = result.unwrap_or(-1);
        println!("  '{}' -> {}", num_str, value);
        
        // Using map to transform success values
        let doubled = parse_number(num_str).map(|n| n * 2);
        match doubled {
            Ok(val) => println!("    Doubled: {}", val),
            Err(_) => println!("    Could not double"),
        }
    }
    
    // Chaining Results
    println!("\nChaining Results:");
    let input = "42";
    let result = parse_number(input)
        .and_then(|n| Ok(divide(n as f64, 2.0).unwrap_or(0.0)))
        .map(|n| n.round() as i32);
    
    match result {
        Ok(value) => println!("  Processed '{}' -> {}", input, value),
        Err(error) => println!("  Processing failed: {}", error),
    }
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.parse::<i32>()
}

/// Demonstrates Option<T> for handling null values
fn demo_option_type() {
    print_subsection_header("Option Type");
    
    print_code_explanation(
        "Option<T> handles null values safely:\n\
        - Some(T): contains a value\n\
        - None: no value present\n\
        - Prevents null pointer exceptions\n\
        - Rich API for safe value handling"
    );
    
    // Basic Option usage
    println!("Basic Option operations:");
    
    let names = vec!["Alice", "Bob", "", "Charlie"];
    
    for name in names {
        let processed = process_name(name);
        match processed {
            Some(result) => println!("  Processed '{}' -> {}", name, result),
            None => println!("  Could not process '{}'", name),
        }
    }
    
    // Option methods
    println!("\nOption methods:");
    
    let maybe_number = Some(42);
    let no_number: Option<i32> = None;
    
    // is_some() and is_none()
    println!("  maybe_number.is_some(): {}", maybe_number.is_some());
    println!("  no_number.is_none(): {}", no_number.is_none());
    
    // unwrap_or() for default values
    println!("  maybe_number.unwrap_or(0): {}", maybe_number.unwrap_or(0));
    println!("  no_number.unwrap_or(0): {}", no_number.unwrap_or(0));
    
    // map() to transform values
    let doubled = maybe_number.map(|x| x * 2);
    println!("  maybe_number.map(|x| x * 2): {:?}", doubled);
    
    // filter() to conditionally keep values
    let filtered = maybe_number.filter(|&x| x > 50);
    println!("  maybe_number.filter(|&x| x > 50): {:?}", filtered);
    
    // Practical example: finding in a list
    println!("\nPractical Option usage:");
    let items = vec!["apple", "banana", "cherry", "date"];
    
    if let Some(index) = find_item(&items, "banana") {
        println!("  Found 'banana' at index {}", index);
    } else {
        println!("  'banana' not found");
    }
    
    if let Some(index) = find_item(&items, "grape") {
        println!("  Found 'grape' at index {}", index);
    } else {
        println!("  'grape' not found");
    }
}

fn process_name(name: &str) -> Option<String> {
    if name.is_empty() {
        None
    } else {
        Some(format!("Hello, {}!", name))
    }
}

fn find_item(items: &[&str], target: &str) -> Option<usize> {
    for (index, &item) in items.iter().enumerate() {
        if item == target {
            return Some(index);
        }
    }
    None
}

/// Demonstrates error propagation with the ? operator
fn demo_error_propagation() {
    print_subsection_header("Error Propagation");
    
    print_code_explanation(
        "The ? operator simplifies error propagation:\n\
        - Automatically returns early on Err\n\
        - Unwraps Ok values\n\
        - Converts between compatible error types\n\
        - Makes error handling code cleaner"
    );
    
    // Without ? operator (verbose)
    println!("Without ? operator:");
    match read_file_verbose("test.txt") {
        Ok(contents) => println!("  File contents: {}", contents),
        Err(error) => println!("  Error reading file: {}", error),
    }
    
    // With ? operator (concise)
    println!("\nWith ? operator:");
    match read_file_concise("test.txt") {
        Ok(contents) => println!("  File contents: {}", contents),
        Err(error) => println!("  Error reading file: {}", error),
    }
    
    // Chaining operations with ?
    println!("\nChaining with ? operator:");
    match process_config_file("config.txt") {
        Ok(config) => println!("  Processed config: {:?}", config),
        Err(error) => println!("  Config processing failed: {}", error),
    }
    
    // ? with Option
    println!("\n? operator with Option:");
    let numbers = vec![Some(1), Some(2), None, Some(4)];
    match sum_options(&numbers) {
        Some(sum) => println!("  Sum of options: {}", sum),
        None => println!("  Could not sum (contains None)"),
    }
    
    let all_numbers = vec![Some(1), Some(2), Some(3), Some(4)];
    match sum_options(&all_numbers) {
        Some(sum) => println!("  Sum of all numbers: {}", sum),
        None => println!("  Could not sum (contains None)"),
    }
}

// Verbose error handling without ?
fn read_file_verbose(filename: &str) -> Result<String, io::Error> {
    let file_result = File::open(filename);
    let mut file = match file_result {
        Ok(file) => file,
        Err(error) => return Err(error),
    };
    
    let mut contents = String::new();
    match file.read_to_string(&mut contents) {
        Ok(_) => Ok(contents),
        Err(error) => Err(error),
    }
}

// Concise error handling with ?
fn read_file_concise(filename: &str) -> Result<String, io::Error> {
    let mut file = File::open(filename)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

// Even more concise
fn read_file_super_concise(filename: &str) -> Result<String, io::Error> {
    std::fs::read_to_string(filename)
}

#[derive(Debug)]
struct Config {
    name: String,
    value: i32,
}

fn process_config_file(filename: &str) -> Result<Config, Box<dyn Error>> {
    let contents = std::fs::read_to_string(filename)
        .unwrap_or_else(|_| "default_config=42".to_string()); // Provide default if file doesn't exist
    
    let parts: Vec<&str> = contents.trim().split('=').collect();
    if parts.len() != 2 {
        return Err("Invalid config format".into());
    }
    
    let name = parts[0].to_string();
    let value = parts[1].parse::<i32>()?;
    
    Ok(Config { name, value })
}

// ? operator with Option
fn sum_options(numbers: &[Option<i32>]) -> Option<i32> {
    let mut sum = 0;
    for &num_opt in numbers {
        sum += num_opt?; // Returns None if any element is None
    }
    Some(sum)
}

/// Demonstrates custom error types
fn demo_custom_errors() {
    print_subsection_header("Custom Error Types");
    
    print_code_explanation(
        "Custom error types provide better error information:\n\
        - Implement std::error::Error trait\n\
        - Provide specific error variants\n\
        - Enable better error handling and debugging\n\
        - Can be converted from other error types"
    );
    
    // Using custom errors
    println!("Custom error examples:");
    
    let test_cases = vec![
        ("42", "2"),
        ("not_a_number", "2"),
        ("42", "0"),
        ("100", "3"),
    ];
    
    for (a_str, b_str) in test_cases {
        match safe_divide(a_str, b_str) {
            Ok(result) => println!("  {} / {} = {}", a_str, b_str, result),
            Err(error) => {
                println!("  Error dividing {} / {}: {}", a_str, b_str, error);
                println!("    Error type: {:?}", error);
                
                // Pattern matching on custom error types
                match error {
                    MathError::ParseError(_) => println!("    -> This is a parsing error"),
                    MathError::DivisionByZero => println!("    -> This is a division by zero error"),
                }
            }
        }
    }
    
    // Error chaining
    println!("\nError chaining:");
    match complex_calculation("abc", "def") {
        Ok(result) => println!("  Complex calculation result: {}", result),
        Err(error) => {
            println!("  Complex calculation failed: {}", error);
            
            // Walk the error chain
            let mut source = error.source();
            while let Some(err) = source {
                println!("    Caused by: {}", err);
                source = err.source();
            }
        }
    }
}

// Custom error type
#[derive(Debug)]
enum MathError {
    ParseError(ParseIntError),
    DivisionByZero,
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MathError::ParseError(err) => write!(f, "Parse error: {}", err),
            MathError::DivisionByZero => write!(f, "Division by zero"),
        }
    }
}

impl Error for MathError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            MathError::ParseError(err) => Some(err),
            MathError::DivisionByZero => None,
        }
    }
}

impl From<ParseIntError> for MathError {
    fn from(err: ParseIntError) -> Self {
        MathError::ParseError(err)
    }
}

fn safe_divide(a_str: &str, b_str: &str) -> Result<f64, MathError> {
    let a: i32 = a_str.parse()?; // Automatically converts ParseIntError to MathError
    let b: i32 = b_str.parse()?;
    
    if b == 0 {
        return Err(MathError::DivisionByZero);
    }
    
    Ok(a as f64 / b as f64)
}

fn complex_calculation(x_str: &str, y_str: &str) -> Result<f64, Box<dyn Error>> {
    let result = safe_divide(x_str, y_str)?;
    Ok(result * 2.0)
}

/// Demonstrates panic handling for unrecoverable errors
fn demo_panic_handling() {
    print_subsection_header("Panic Handling");
    
    print_code_explanation(
        "Panics for unrecoverable errors:\n\
        - Use panic! for bugs and impossible states\n\
        - Prefer Result for recoverable errors\n\
        - Can catch panics with std::panic::catch_unwind\n\
        - Panics unwind the stack by default"
    );
    
    println!("Panic examples (safely caught):");
    
    // Catching panics (not recommended for normal error handling)
    let result = std::panic::catch_unwind(|| {
        // This would normally panic
        let v = vec![1, 2, 3];
        v[10] // Index out of bounds
    });
    
    match result {
        Ok(_) => println!("  No panic occurred"),
        Err(_) => println!("  Caught a panic (index out of bounds)"),
    }
    
    // Demonstrating when to use panic vs Result
    println!("\nWhen to use panic vs Result:");
    println!("  Use Result for:");
    println!("    - Expected errors (file not found, network timeout)");
    println!("    - User input validation");
    println!("    - Recoverable failures");
    
    println!("  Use panic for:");
    println!("    - Programming bugs (array bounds, null pointer)");
    println!("    - Impossible states");
    println!("    - Contract violations");
    
    // Safe array access
    println!("\nSafe array access:");
    let numbers = vec![1, 2, 3, 4, 5];
    
    // Safe: returns Option
    match numbers.get(10) {
        Some(value) => println!("  numbers[10] = {}", value),
        None => println!("  Index 10 is out of bounds"),
    }
    
    // Would panic: numbers[10]
    println!("  Using .get() prevents panics");
}

/// Demonstrates error handling best practices
fn demo_error_best_practices() {
    print_subsection_header("Error Handling Best Practices");
    
    print_code_explanation(
        "Error handling best practices:\n\
        - Use Result for recoverable errors\n\
        - Use Option for missing values\n\
        - Create meaningful error messages\n\
        - Use ? operator for propagation\n\
        - Consider error ergonomics"
    );
    
    println!("Best practices examples:");
    
    // Good: Specific error types
    match validate_email("user@example.com") {
        Ok(email) => println!("  Valid email: {}", email),
        Err(error) => println!("  Invalid email: {}", error),
    }
    
    match validate_email("invalid-email") {
        Ok(email) => println!("  Valid email: {}", email),
        Err(error) => println!("  Invalid email: {}", error),
    }
    
    // Good: Composable operations
    println!("\nComposable error handling:");
    let user_data = vec![
        ("Alice", "25", "alice@example.com"),
        ("Bob", "not_a_number", "bob@example.com"),
        ("Charlie", "30", "invalid-email"),
    ];
    
    for (name, age_str, email) in user_data {
        match create_user(name, age_str, email) {
            Ok(user) => println!("  Created user: {:?}", user),
            Err(error) => println!("  Failed to create user {}: {}", name, error),
        }
    }
    
    // Error handling patterns
    println!("\nCommon error handling patterns:");
    println!("  1. Early return with ?");
    println!("  2. Default values with unwrap_or()");
    println!("  3. Transformation with map()");
    println!("  4. Chaining with and_then()");
    println!("  5. Recovery with or_else()");
}

#[derive(Debug)]
enum ValidationError {
    InvalidEmail,
    InvalidAge,
    EmptyName,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValidationError::InvalidEmail => write!(f, "Invalid email format"),
            ValidationError::InvalidAge => write!(f, "Invalid age"),
            ValidationError::EmptyName => write!(f, "Name cannot be empty"),
        }
    }
}

impl Error for ValidationError {}

fn validate_email(email: &str) -> Result<String, ValidationError> {
    if email.contains('@') && email.contains('.') {
        Ok(email.to_string())
    } else {
        Err(ValidationError::InvalidEmail)
    }
}

#[derive(Debug)]
struct User {
    name: String,
    age: u32,
    email: String,
}

fn create_user(name: &str, age_str: &str, email: &str) -> Result<User, Box<dyn Error>> {
    if name.is_empty() {
        return Err(ValidationError::EmptyName.into());
    }
    
    let age = age_str.parse::<u32>()
        .map_err(|_| ValidationError::InvalidAge)?;
    
    let validated_email = validate_email(email)?;
    
    Ok(User {
        name: name.to_string(),
        age,
        email: validated_email,
    })
}