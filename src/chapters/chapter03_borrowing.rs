// Chapter 3: Borrowing and References
// This chapter covers borrowing and references including:
// - References and borrowing
// - Mutable and immutable references
// - Borrowing rules and restrictions
// - Dangling references prevention

use crate::{ChapterDemo, utils::*};

pub struct Chapter03;

impl ChapterDemo for Chapter03 {
    fn run_demo(&self) {
        print_section_header("Chapter 3: Borrowing and References");
        println!("Learning how to use references without taking ownership");
        
        demo_basic_references();
        demo_mutable_references();
        demo_borrowing_rules();
        demo_reference_scope();
        demo_dangling_references();
        
        print_section_header("Chapter 3 Complete!");
        println!("You've mastered borrowing and references in Rust.");
        println!("Next: Chapter 4 will cover lifetimes and advanced reference management.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Borrowing and References"
    }
    
    fn get_description(&self) -> &str {
        "Understanding references, borrowing rules, and how to use data without taking ownership"
    }
    
    fn get_chapter_number(&self) -> u8 {
        3
    }
}

/// Demonstrates basic references and borrowing
fn demo_basic_references() {
    print_subsection_header("Basic References and Borrowing");
    
    print_code_explanation(
        "References allow you to use a value without taking ownership:\n\
        - & creates a reference (borrowing)\n\
        - References are immutable by default\n\
        - The original owner retains ownership\n\
        - No need to return ownership"
    );
    
    // Basic reference example
    let s1 = String::from("hello world");
    println!("Original string: {}", s1);
    
    // Pass by reference instead of moving
    let len = calculate_length(&s1); // &s1 creates a reference
    println!("Length of '{}' is {}", s1, len); // s1 is still valid!
    
    // Multiple references are allowed
    let r1 = &s1;
    let r2 = &s1;
    let r3 = &s1;
    
    println!("Multiple references:");
    println!("  r1: {}", r1);
    println!("  r2: {}", r2);
    println!("  r3: {}", r3);
    println!("  Original s1 still valid: {}", s1);
    
    // References to different types
    let number = 42;
    let number_ref = &number;
    println!("Number: {}, Reference to number: {}", number, number_ref);
    
    // Dereferencing (usually automatic)
    let x = 5;
    let y = &x;
    println!("x = {}, y = {}", x, y);
    println!("Explicit dereference: *y = {}", *y);
}

fn calculate_length(s: &String) -> usize {
    println!("  Function received reference to: {}", s);
    s.len()
} // s goes out of scope, but since it's just a reference, nothing is dropped

/// Demonstrates mutable references
fn demo_mutable_references() {
    print_subsection_header("Mutable References");
    
    print_code_explanation(
        "Mutable references allow you to modify borrowed data:\n\
        - &mut creates a mutable reference\n\
        - The original variable must be mutable\n\
        - Only one mutable reference allowed at a time\n\
        - Cannot have immutable and mutable references simultaneously"
    );
    
    // Mutable reference example
    let mut s = String::from("hello");
    println!("Original: {}", s);
    
    change_string(&mut s); // Pass mutable reference
    println!("After modification: {}", s);
    
    // Demonstrating modification through reference
    let mut number = 10;
    println!("Number before: {}", number);
    
    {
        let number_ref = &mut number;
        *number_ref += 5; // Modify through reference
        println!("Modified through reference: {}", number_ref);
    } // Mutable reference goes out of scope
    
    println!("Number after: {}", number);
    
    // Multiple mutable references (not at the same time)
    let mut value = String::from("mutable");
    
    {
        let r1 = &mut value;
        r1.push_str(" reference");
        println!("First mutable reference: {}", r1);
    } // r1 goes out of scope
    
    {
        let r2 = &mut value;
        r2.push_str(" example");
        println!("Second mutable reference: {}", r2);
    } // r2 goes out of scope
    
    println!("Final value: {}", value);
}

fn change_string(some_string: &mut String) {
    some_string.push_str(", world!");
    println!("  Function modified string to: {}", some_string);
}

/// Demonstrates borrowing rules and restrictions
fn demo_borrowing_rules() {
    print_subsection_header("Borrowing Rules");
    
    print_code_explanation(
        "Rust's borrowing rules prevent data races:\n\
        1. Any number of immutable references OR exactly one mutable reference\n\
        2. References must always be valid (no dangling references)\n\
        3. These rules are enforced at compile time"
    );
    
    // Rule 1: Multiple immutable references OK
    println!("Multiple immutable references:");
    let data = String::from("shared data");
    let r1 = &data;
    let r2 = &data;
    let r3 = &data;
    println!("  r1: {}, r2: {}, r3: {}", r1, r2, r3);
    
    // Rule 1: Only one mutable reference
    println!("\nOne mutable reference:");
    let mut data2 = String::from("exclusive data");
    {
        let r1 = &mut data2;
        r1.push_str(" modified");
        println!("  Mutable reference: {}", r1);
        // let r2 = &mut data2; // This would cause a compile error!
    }
    
    // Mixing immutable and mutable references
    println!("\nReference scope rules:");
    let mut s = String::from("scope example");
    
    let r1 = &s; // Immutable reference
    let r2 = &s; // Another immutable reference
    println!("  Immutable references: {} and {}", r1, r2);
    // r1 and r2 are no longer used after this point
    
    let r3 = &mut s; // Mutable reference - OK because r1 and r2 are done
    r3.push_str(" - modified");
    println!("  Mutable reference: {}", r3);
    
    // Demonstrating the prevention of data races
    println!("\nData race prevention:");
    println!("  Rust prevents:");
    println!("  - Reading while writing (immutable + mutable refs)");
    println!("  - Writing while reading (mutable + immutable refs)");
    println!("  - Multiple writers (multiple mutable refs)");
    println!("  This eliminates entire classes of bugs at compile time!");
}

/// Demonstrates reference scope and lifetime
fn demo_reference_scope() {
    print_subsection_header("Reference Scope");
    
    print_code_explanation(
        "Reference scope and validity:\n\
        - References are valid from creation until last use\n\
        - Non-Lexical Lifetimes (NLL) allows more flexible borrowing\n\
        - Compiler tracks when references are actually used"
    );
    
    println!("Reference scope examples:");
    
    let mut s = String::from("scope test");
    
    // Traditional thinking: references live until end of scope
    // Reality: references live until last use (NLL)
    
    let r1 = &s;
    let r2 = &s;
    println!("  Using immutable references: {} and {}", r1, r2);
    // r1 and r2 are last used here, so they "end" here
    
    let r3 = &mut s; // This is OK! r1 and r2 are no longer active
    r3.push_str(" - updated");
    println!("  Using mutable reference: {}", r3);
    
    // Demonstrating scope with blocks
    println!("\nScope with blocks:");
    let outer_data = String::from("outer");
    
    {
        let inner_ref = &outer_data;
        println!("    Inner scope can reference outer data: {}", inner_ref);
    } // inner_ref goes out of scope, but outer_data is still valid
    
    println!("  Outer data still accessible: {}", outer_data);
    
    // Function scope
    println!("\nFunction scope:");
    let function_data = String::from("function example");
    let result = use_reference(&function_data);
    println!("  Function returned: {}", result);
    println!("  Original data still valid: {}", function_data);
}

fn use_reference(s: &String) -> usize {
    println!("    Function processing: {}", s);
    s.len()
}

/// Demonstrates how Rust prevents dangling references
fn demo_dangling_references() {
    print_subsection_header("Dangling Reference Prevention");
    
    print_code_explanation(
        "Rust prevents dangling references at compile time:\n\
        - Cannot return references to local variables\n\
        - Cannot create references to dropped values\n\
        - Lifetime system ensures references are always valid"
    );
    
    println!("Dangling reference prevention:");
    
    // This function would create a dangling reference (won't compile)
    // let reference_to_nothing = dangle(); // Compile error!
    
    // Instead, return owned data
    let owned_string = no_dangle();
    println!("  Returned owned string: {}", owned_string);
    
    // Demonstrating why dangling references are dangerous
    println!("\nWhy dangling references are prevented:");
    println!("  - Memory safety: prevents use-after-free bugs");
    println!("  - Predictable behavior: no undefined behavior");
    println!("  - Compile-time guarantee: catches errors before runtime");
    
    // Valid reference patterns
    println!("\nValid reference patterns:");
    let data = String::from("valid data");
    let valid_ref = get_reference(&data);
    println!("  Valid reference: {}", valid_ref);
    
    // Reference to static data (always valid)
    let static_ref = get_static_reference();
    println!("  Reference to static data: {}", static_ref);
}

// This function would cause a compile error - dangling reference
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s // Error! Returning reference to local variable
// } // s goes out of scope and is dropped

// Correct way: return owned data
fn no_dangle() -> String {
    let s = String::from("hello");
    s // Return ownership, no reference needed
}

fn get_reference(s: &String) -> &String {
    s // Valid: returning the same reference we received
}

fn get_static_reference() -> &'static str {
    "I'm a string literal with static lifetime"
}