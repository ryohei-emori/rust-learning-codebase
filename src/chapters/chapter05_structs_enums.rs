// Chapter 5: Structs and Enums
// This chapter covers custom data types including:
// - Struct definitions and instantiation
// - Methods and associated functions
// - Enum definitions and variants
// - Pattern matching with match
// - Option and Result enums

use crate::{ChapterDemo, utils::*};

pub struct Chapter05;

impl ChapterDemo for Chapter05 {
    fn run_demo(&self) {
        print_section_header("Chapter 5: Structs and Enums");
        println!("Creating custom data types with structs and enums");
        
        demo_basic_structs();
        demo_struct_methods();
        demo_basic_enums();
        demo_pattern_matching();
        demo_option_enum();
        demo_advanced_enums();
        
        print_section_header("Chapter 5 Complete!");
        println!("You've learned to create and use custom data types in Rust.");
        println!("Next: Chapter 6 will cover traits for shared behavior.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Structs and Enums"
    }
    
    fn get_description(&self) -> &str {
        "Custom data types including struct definitions, methods, enums, and pattern matching"
    }
    
    fn get_chapter_number(&self) -> u8 {
        5
    }
}

/// Demonstrates basic struct definitions and usage
fn demo_basic_structs() {
    print_subsection_header("Basic Structs");
    
    print_code_explanation(
        "Structs let you create custom data types:\n\
        - Group related data together\n\
        - Named fields with types\n\
        - Can be instantiated with field values\n\
        - Support field access with dot notation"
    );
    
    // Basic struct instantiation
    let user1 = User {
        email: String::from("user@example.com"),
        username: String::from("someuser123"),
        active: true,
        sign_in_count: 1,
    };
    
    println!("User struct:");
    println!("  Email: {}", user1.email);
    println!("  Username: {}", user1.username);
    println!("  Active: {}", user1.active);
    println!("  Sign-in count: {}", user1.sign_in_count);
    
    // Mutable struct
    let mut user2 = User {
        email: String::from("another@example.com"),
        username: String::from("anotherusername567"),
        active: true,
        sign_in_count: 1,
    };
    
    user2.email = String::from("newemail@example.com");
    println!("\nMutable struct (after email change):");
    println!("  New email: {}", user2.email);
    
    // Struct update syntax
    let user3 = User {
        email: String::from("third@example.com"),
        username: String::from("thirduser"),
        ..user1 // Use remaining fields from user1
    };
    
    println!("\nStruct update syntax:");
    println!("  User3 email: {}", user3.email);
    println!("  User3 active (from user1): {}", user3.active);
    
    // Tuple structs
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    
    println!("\nTuple structs:");
    println!("  Black color: ({}, {}, {})", black.0, black.1, black.2);
    println!("  Origin point: ({}, {}, {})", origin.0, origin.1, origin.2);
    
    // Unit-like structs
    let subject = AlwaysEqual;
    println!("\nUnit-like struct: {:?}", subject);
}

// Regular struct
#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// Tuple structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// Unit-like struct
#[derive(Debug)]
struct AlwaysEqual;

/// Demonstrates struct methods and associated functions
fn demo_struct_methods() {
    print_subsection_header("Struct Methods");
    
    print_code_explanation(
        "Methods and associated functions:\n\
        - Methods: functions defined on structs with &self parameter\n\
        - Associated functions: functions without self (like constructors)\n\
        - Defined in impl blocks\n\
        - Called with dot notation (methods) or :: (associated functions)"
    );
    
    // Using associated function (constructor)
    let rect1 = Rectangle::new(30, 50);
    println!("Rectangle created with new(): {:?}", rect1);
    
    // Using methods
    println!("Rectangle area: {}", rect1.area());
    println!("Rectangle perimeter: {}", rect1.perimeter());
    
    // Method that takes another parameter
    let rect2 = Rectangle::new(10, 40);
    let rect3 = Rectangle::new(60, 45);
    
    println!("\nRectangle comparisons:");
    println!("  Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("  Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
    
    // Method that modifies self
    let mut rect4 = Rectangle::new(20, 30);
    println!("Before scaling: {:?}", rect4);
    rect4.scale(2.0);
    println!("After scaling by 2.0: {:?}", rect4);
    
    // Associated function for creating squares
    let square = Rectangle::square(25);
    println!("Square created: {:?}", square);
    println!("Square area: {}", square.area());
    
    // Multiple impl blocks (allowed)
    println!("Is square actually square? {}", square.is_square());
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Associated function (constructor)
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }
    
    // Associated function for creating squares
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
    
    // Method that calculates area
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    // Method that calculates perimeter
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
    
    // Method that takes another Rectangle as parameter
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    
    // Method that modifies self
    fn scale(&mut self, factor: f64) {
        self.width = (self.width as f64 * factor) as u32;
        self.height = (self.height as f64 * factor) as u32;
    }
}

// Multiple impl blocks are allowed
impl Rectangle {
    fn is_square(&self) -> bool {
        self.width == self.height
    }
}

/// Demonstrates basic enum definitions and usage
fn demo_basic_enums() {
    print_subsection_header("Basic Enums");
    
    print_code_explanation(
        "Enums define types with multiple possible variants:\n\
        - Each variant can have different data\n\
        - More powerful than enums in other languages\n\
        - Can have methods like structs\n\
        - Used extensively in Rust standard library"
    );
    
    // Basic enum usage
    let home = IpAddrKind::V4;
    let loopback = IpAddrKind::V6;
    
    println!("IP address kinds:");
    println!("  Home: {:?}", home);
    println!("  Loopback: {:?}", loopback);
    
    // Enum variants with data
    let home_addr = IpAddr::V4(127, 0, 0, 1);
    let loopback_addr = IpAddr::V6(String::from("::1"));
    
    println!("\nIP addresses with data:");
    println!("  Home: {:?}", home_addr);
    println!("  Loopback: {:?}", loopback_addr);
    
    // Enum with different types of data
    let msg1 = Message::Quit;
    let msg2 = Message::Move { x: 10, y: 20 };
    let msg3 = Message::Write(String::from("Hello, world!"));
    let msg4 = Message::ChangeColor(255, 0, 0);
    
    println!("\nDifferent message types:");
    println!("  Quit: {:?}", msg1);
    println!("  Move: {:?}", msg2);
    println!("  Write: {:?}", msg3);
    println!("  ChangeColor: {:?}", msg4);
    
    // Enum methods
    msg1.call();
    msg2.call();
    msg3.call();
    msg4.call();
}

#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("    Quit message called"),
            Message::Move { x, y } => println!("    Move to ({}, {})", x, y),
            Message::Write(text) => println!("    Write: {}", text),
            Message::ChangeColor(r, g, b) => println!("    Change color to RGB({}, {}, {})", r, g, b),
        }
    }
}

/// Demonstrates pattern matching with match expressions
fn demo_pattern_matching() {
    print_subsection_header("Pattern Matching");
    
    print_code_explanation(
        "Pattern matching with match:\n\
        - Exhaustive: must handle all possible cases\n\
        - Powerful: can destructure data\n\
        - Match guards: additional conditions\n\
        - Catch-all patterns with _ or variable names"
    );
    
    // Basic pattern matching
    let coin = Coin::Quarter(UsState::Alaska);
    let value = value_in_cents(&coin);
    println!("Coin value: {} cents", value);
    
    // Pattern matching with data extraction
    let coins = vec![
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alaska),
        Coin::Quarter(UsState::Alabama),
    ];
    
    println!("\nCoin analysis:");
    for coin in &coins {
        match coin {
            Coin::Penny => println!("  Lucky penny!"),
            Coin::Nickel => println!("  Nickel found"),
            Coin::Dime => println!("  Dime discovered"),
            Coin::Quarter(state) => println!("  Quarter from {:?}", state),
        }
    }
    
    // Match with ranges and guards
    let numbers = vec![1, 5, 13, 42, 100];
    
    println!("\nNumber categorization:");
    for &num in &numbers {
        match num {
            1 => println!("  {} is one", num),
            2..=10 => println!("  {} is between 2 and 10", num),
            n if n % 2 == 0 => println!("  {} is even", n),
            n if n > 50 => println!("  {} is large", n),
            _ => println!("  {} is something else", num),
        }
    }
    
    // Destructuring structs and tuples
    let point = Point3D { x: 0, y: 7, z: 0 };
    
    match point {
        Point3D { x: 0, y, z: 0 } => println!("  Point on Y axis at {}", y),
        Point3D { x: 0, y: 0, z } => println!("  Point on Z axis at {}", z),
        Point3D { x, y: 0, z: 0 } => println!("  Point on X axis at {}", x),
        Point3D { x, y, z } => println!("  Point in space at ({}, {}, {})", x, y, z),
    }
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    // ... (would have all 50 states)
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("  Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("  State quarter from {:?}!", state);
            25
        }
    }
}

struct Point3D {
    x: i32,
    y: i32,
    z: i32,
}

/// Demonstrates the Option enum for handling null values
fn demo_option_enum() {
    print_subsection_header("Option Enum");
    
    print_code_explanation(
        "Option<T> enum for handling null values safely:\n\
        - Some(T): contains a value of type T\n\
        - None: represents no value\n\
        - Forces explicit handling of null cases\n\
        - Prevents null pointer exceptions at compile time"
    );
    
    // Basic Option usage
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;
    
    println!("Option values:");
    println!("  Some number: {:?}", some_number);
    println!("  Some string: {:?}", some_string);
    println!("  Absent number: {:?}", absent_number);
    
    // Pattern matching with Option
    let numbers = vec![Some(1), None, Some(3), Some(4), None];
    
    println!("\nProcessing Option values:");
    for (i, opt_num) in numbers.iter().enumerate() {
        match opt_num {
            Some(num) => println!("  Position {}: Found number {}", i, num),
            None => println!("  Position {}: No number found", i),
        }
    }
    
    // Using Option methods
    let x: Option<i32> = Some(2);
    let y: Option<i32> = None;
    
    println!("\nOption methods:");
    println!("  x.is_some(): {}", x.is_some());
    println!("  x.is_none(): {}", x.is_none());
    println!("  y.is_some(): {}", y.is_some());
    println!("  y.is_none(): {}", y.is_none());
    
    // Unwrapping (use carefully!)
    println!("  x.unwrap(): {}", x.unwrap());
    println!("  y.unwrap_or(0): {}", y.unwrap_or(0));
    
    // Map and other functional methods
    let doubled = x.map(|n| n * 2);
    println!("  x.map(|n| n * 2): {:?}", doubled);
    
    // Practical example: finding an item
    let items = vec!["apple", "banana", "cherry"];
    let found = find_item(&items, "banana");
    
    match found {
        Some(index) => println!("  Found 'banana' at index {}", index),
        None => println!("  'banana' not found"),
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

/// Demonstrates advanced enum patterns
fn demo_advanced_enums() {
    print_subsection_header("Advanced Enum Patterns");
    
    print_code_explanation(
        "Advanced enum usage patterns:\n\
        - Enums with generic types\n\
        - Recursive enums (like linked lists)\n\
        - Enums implementing traits\n\
        - Complex pattern matching scenarios"
    );
    
    // Generic enum
    let integer_result: Result<i32, String> = Ok(42);
    let string_result: Result<String, String> = Err("Something went wrong".to_string());
    
    println!("Generic Result enum:");
    match integer_result {
        Ok(value) => println!("  Success: {}", value),
        Err(error) => println!("  Error: {}", error),
    }
    
    match string_result {
        Ok(value) => println!("  Success: {}", value),
        Err(error) => println!("  Error: {}", error),
    }
    
    // Recursive enum (simplified linked list)
    let list = List::Cons(1, 
        Box::new(List::Cons(2, 
            Box::new(List::Cons(3, 
                Box::new(List::Nil))))));
    
    println!("\nLinked list:");
    print_list(&list);
    
    // Enum with methods and traits
    let shapes = vec![
        Shape::Circle { radius: 5.0 },
        Shape::Rectangle { width: 10.0, height: 20.0 },
        Shape::Triangle { base: 8.0, height: 12.0 },
    ];
    
    println!("\nShape calculations:");
    for shape in &shapes {
        println!("  {:?}", shape);
        println!("    Area: {:.2}", shape.area());
        println!("    Perimeter: {:.2}", shape.perimeter());
    }
}

// Recursive enum
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn print_list(list: &List) {
    match list {
        List::Cons(value, next) => {
            print!("  {} -> ", value);
            print_list(next);
        }
        List::Nil => println!("Nil"),
    }
}

// Enum with methods
#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }
    
    fn perimeter(&self) -> f64 {
        match self {
            Shape::Circle { radius } => 2.0 * std::f64::consts::PI * radius,
            Shape::Rectangle { width, height } => 2.0 * (width + height),
            Shape::Triangle { base, height } => {
                // Simplified: assuming isosceles triangle
                let side = (height * height + (base / 2.0) * (base / 2.0)).sqrt();
                base + 2.0 * side
            }
        }
    }
}