// Chapter 2: Ownership System
// This chapter covers Rust's unique ownership system including:
// - Ownership rules and principles
// - Move semantics
// - Stack vs heap allocation
// - Scope and dropping

use crate::{ChapterDemo, utils::*};

pub struct Chapter02;

impl ChapterDemo for Chapter02 {
    fn run_demo(&self) {
        print_section_header("Chapter 2: Ownership System");
        println!("Understanding Rust's unique ownership system - the key to memory safety");
        
        demo_ownership_rules();
        demo_move_semantics();
        demo_stack_vs_heap();
        demo_scope_and_drop();
        demo_clone_and_copy();
        
        print_section_header("Chapter 2 Complete!");
        println!("You've learned Rust's ownership system - the foundation of memory safety.");
        println!("Next: Chapter 3 will cover borrowing and references.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Ownership System"
    }
    
    fn get_description(&self) -> &str {
        "Understanding Rust's ownership system including move semantics and memory management"
    }
    
    fn get_chapter_number(&self) -> u8 {
        2
    }
}

/// Demonstrates the three ownership rules
fn demo_ownership_rules() {
    print_subsection_header("Ownership Rules");
    
    print_code_explanation(
        "Rust's ownership system follows three key rules:\n\
        1. Each value in Rust has a variable that's called its owner\n\
        2. There can only be one owner at a time\n\
        3. When the owner goes out of scope, the value will be dropped"
    );
    
    // Rule 1: Each value has an owner
    {
        let s = String::from("hello"); // s is the owner of the String
        println!("Owner 's' owns the string: {}", s);
    } // s goes out of scope here and the String is dropped
    
    // Rule 2: Only one owner at a time (demonstrated with move)
    {
        let s1 = String::from("world");
        println!("s1 owns: {}", s1);
        
        let s2 = s1; // s1 is moved to s2, s1 is no longer valid
        println!("s2 now owns: {}", s2);
        // println!("s1: {}", s1); // This would cause a compile error!
        
        println!("s1 is no longer accessible after the move");
    }
    
    // Rule 3: Value is dropped when owner goes out of scope
    {
        let s = String::from("temporary");
        println!("Created temporary string: {}", s);
    } // s is automatically dropped here
    println!("The temporary string has been dropped");
}

/// Demonstrates move semantics with different types
fn demo_move_semantics() {
    print_subsection_header("Move Semantics");
    
    print_code_explanation(
        "Move semantics in Rust:\n\
        - Heap-allocated data (like String, Vec) is moved by default\n\
        - Stack data (like integers, booleans) implements Copy trait\n\
        - After a move, the original variable is no longer valid"
    );
    
    // Move semantics with String (heap data)
    println!("Move semantics with String:");
    let original = String::from("I will be moved");
    println!("  Original: {}", original);
    
    let moved = original; // original is moved to moved
    println!("  After move, 'moved' contains: {}", moved);
    println!("  'original' is no longer accessible");
    
    // Copy semantics with integers (stack data)
    println!("\nCopy semantics with integers:");
    let x = 5;
    let y = x; // x is copied to y, both remain valid
    println!("  x: {}, y: {}", x, y);
    println!("  Both x and y are still accessible");
    
    // Move in function calls
    println!("\nMove in function calls:");
    let s = String::from("function parameter");
    println!("  Before function call: {}", s);
    takes_ownership(s); // s is moved into the function
    println!("  's' is no longer accessible after function call");
    
    // Copy in function calls
    let num = 42;
    println!("  Before function call with number: {}", num);
    makes_copy(num); // num is copied into the function
    println!("  'num' is still accessible: {}", num);
}

fn takes_ownership(some_string: String) {
    println!("    Function received: {}", some_string);
} // some_string goes out of scope and is dropped

fn makes_copy(some_integer: i32) {
    println!("    Function received copy: {}", some_integer);
} // some_integer goes out of scope, but it's just a copy

/// Demonstrates stack vs heap allocation
fn demo_stack_vs_heap() {
    print_subsection_header("Stack vs Heap");
    
    print_code_explanation(
        "Understanding memory allocation:\n\
        - Stack: Fast, fixed-size data, automatically managed\n\
        - Heap: Slower, variable-size data, manually managed (but Rust automates this)\n\
        - Ownership rules primarily apply to heap-allocated data"
    );
    
    // Stack allocation - fast, fixed size
    println!("Stack allocation:");
    let stack_number = 42; // Stored on stack
    let stack_array = [1, 2, 3, 4, 5]; // Fixed size, stored on stack
    println!("  Number on stack: {}", stack_number);
    println!("  Array on stack: {:?}", stack_array);
    
    // Heap allocation - flexible size, but slower
    println!("\nHeap allocation:");
    let heap_string = String::from("I'm on the heap!"); // Variable size, stored on heap
    let mut heap_vector = Vec::new(); // Dynamic array on heap
    heap_vector.push(1);
    heap_vector.push(2);
    heap_vector.push(3);
    
    println!("  String on heap: {}", heap_string);
    println!("  Vector on heap: {:?}", heap_vector);
    
    // Demonstrating growth (only possible with heap allocation)
    println!("\nDynamic growth (heap only):");
    let mut dynamic_string = String::from("Start");
    println!("  Initial: {}", dynamic_string);
    dynamic_string.push_str(" -> Growing");
    println!("  After growth: {}", dynamic_string);
    dynamic_string.push_str(" -> Even more!");
    println!("  After more growth: {}", dynamic_string);
}

/// Demonstrates scope and automatic dropping
fn demo_scope_and_drop() {
    print_subsection_header("Scope and Drop");
    
    print_code_explanation(
        "Rust automatically calls 'drop' when variables go out of scope:\n\
        - No need for manual memory management\n\
        - No garbage collector needed\n\
        - Deterministic cleanup at compile time"
    );
    
    println!("Demonstrating scope and automatic cleanup:");
    
    {
        let outer = String::from("I'm in outer scope");
        println!("  Outer scope: {}", outer);
        
        {
            let inner = String::from("I'm in inner scope");
            println!("    Inner scope: {}", inner);
            println!("    Both outer and inner are accessible here");
            println!("    Outer: {}, Inner: {}", outer, inner);
        } // inner is dropped here
        
        println!("  Back to outer scope");
        println!("  Outer still accessible: {}", outer);
        println!("  Inner is no longer accessible (dropped)");
    } // outer is dropped here
    
    println!("Back to main scope - both variables have been dropped");
    
    // Demonstrating early drop
    println!("\nEarly drop with std::mem::drop:");
    let early_drop = String::from("I'll be dropped early");
    println!("  Created: {}", early_drop);
    std::mem::drop(early_drop); // Explicitly drop early
    println!("  Variable has been explicitly dropped");
    // println!("  {}", early_drop); // This would cause a compile error!
}

/// Demonstrates Clone and Copy traits
fn demo_clone_and_copy() {
    print_subsection_header("Clone and Copy Traits");
    
    print_code_explanation(
        "Ways to work with ownership:\n\
        - Copy trait: Automatic copying for simple types (stack data)\n\
        - Clone trait: Explicit deep copying for complex types\n\
        - Understanding when to use each approach"
    );
    
    // Copy trait (automatic for simple types)
    println!("Copy trait (automatic):");
    let original_num = 42;
    let copied_num = original_num; // Automatic copy
    println!("  Original: {}, Copy: {}", original_num, copied_num);
    println!("  Both remain valid after 'copy'");
    
    // Clone trait (explicit for complex types)
    println!("\nClone trait (explicit):");
    let original_string = String::from("Original data");
    let cloned_string = original_string.clone(); // Explicit clone
    println!("  Original: {}", original_string);
    println!("  Clone: {}", cloned_string);
    println!("  Both remain valid after clone");
    
    // Demonstrating the cost difference
    println!("\nPerformance considerations:");
    println!("  Copy: Very fast (just copying bits)");
    println!("  Clone: Potentially expensive (allocates new memory)");
    
    // When to use each
    println!("\nWhen to use:");
    println!("  Copy: Automatically available for simple types");
    println!("  Clone: Use sparingly, when you need independent copies");
    println!("  Move: Default behavior, most efficient for ownership transfer");
    
    // Example with vectors
    let vec1 = vec![1, 2, 3, 4, 5];
    let vec2 = vec1.clone(); // Expensive: allocates new memory and copies all elements
    println!("  Vector original: {:?}", vec1);
    println!("  Vector clone: {:?}", vec2);
}