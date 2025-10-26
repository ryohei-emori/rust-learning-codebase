// Rust Learning Codebase - Interactive Chapter Selection
// Main entry point for the learning system

use rust_learning_codebase::utils::{print_section_header, print_separator};
use std::io::{self, Write};

fn main() {
    print_welcome_message();
    
    loop {
        print_main_menu();
        
        let choice = get_user_input("Enter your choice: ");
        
        match choice.trim() {
            "1" => run_all_chapters(),
            "2" => run_specific_chapter(),
            "3" => show_chapter_list(),
            "4" => show_help(),
            "5" | "q" | "quit" => {
                println!("Thank you for learning Rust! 🦀");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
        
        println!("\nPress Enter to continue...");
        let _ = io::stdin().read_line(&mut String::new());
    }
}

fn print_welcome_message() {
    print_section_header("🦀 Welcome to Rust Learning Codebase 🦀");
    println!("A comprehensive learning resource for Rust programming concepts.");
    println!("Each chapter demonstrates specific Rust features with practical examples.");
    println!("\nThis interactive system will guide you through:");
    println!("• 10 progressive chapters covering fundamental to advanced topics");
    println!("• Hands-on code examples you can run and experiment with");
    println!("• Clear explanations of Rust concepts and best practices");
}

fn print_main_menu() {
    print_separator();
    println!("\n📚 Main Menu:");
    println!("1. Run all chapters in sequence");
    println!("2. Run a specific chapter");
    println!("3. Show chapter list and descriptions");
    println!("4. Show help and usage instructions");
    println!("5. Quit");
    print_separator();
}

fn get_user_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input
}

fn run_all_chapters() {
    use rust_learning_codebase::chapters::*;
    use rust_learning_codebase::ChapterDemo;
    
    print_section_header("Running All Chapters");
    println!("This will execute all 10 chapters in sequence...");
    
    let chapters: Vec<Box<dyn ChapterDemo>> = vec![
        Box::new(chapter01_basics::Chapter01),
        Box::new(chapter02_ownership::Chapter02),
        Box::new(chapter03_borrowing::Chapter03),
        Box::new(chapter04_lifetimes::Chapter04),
        Box::new(chapter05_structs_enums::Chapter05),
        Box::new(chapter06_traits::Chapter06),
        Box::new(chapter07_error_handling::Chapter07),
        Box::new(chapter08_collections::Chapter08),
        Box::new(chapter09_generics::Chapter09),
        Box::new(chapter10_advanced::Chapter10),
    ];
    
    for (i, chapter) in chapters.iter().enumerate() {
        println!("\n🔸 Chapter {}: {}", chapter.get_chapter_number(), chapter.get_chapter_name());
        println!("   {}", chapter.get_description());
        
        println!("\nPress Enter to run this chapter (or 's' to skip)...");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        if input.trim().to_lowercase() != "s" {
            chapter.run_demo();
        } else {
            println!("   Skipped Chapter {}", chapter.get_chapter_number());
        }
        
        if i < chapters.len() - 1 {
            println!("\nPress Enter to continue to next chapter...");
            let _ = io::stdin().read_line(&mut String::new());
        }
    }
    
    println!("\n✅ All chapters completed!");
}

fn run_specific_chapter() {
    use rust_learning_codebase::chapters::*;
    use rust_learning_codebase::ChapterDemo;
    
    print_section_header("Select a Specific Chapter");
    
    let chapters: Vec<Box<dyn ChapterDemo>> = vec![
        Box::new(chapter01_basics::Chapter01),
        Box::new(chapter02_ownership::Chapter02),
        Box::new(chapter03_borrowing::Chapter03),
        Box::new(chapter04_lifetimes::Chapter04),
        Box::new(chapter05_structs_enums::Chapter05),
        Box::new(chapter06_traits::Chapter06),
        Box::new(chapter07_error_handling::Chapter07),
        Box::new(chapter08_collections::Chapter08),
        Box::new(chapter09_generics::Chapter09),
        Box::new(chapter10_advanced::Chapter10),
    ];
    
    println!("Available chapters:");
    for chapter in &chapters {
        println!("{}. {} - {}", chapter.get_chapter_number(), chapter.get_chapter_name(), chapter.get_description());
    }
    
    let choice = get_user_input("\nEnter chapter number (1-10): ");
    
    match choice.trim().parse::<usize>() {
        Ok(num) if num >= 1 && num <= chapters.len() => {
            let chapter = &chapters[num - 1];
            println!("\n🔸 Running Chapter {}: {}", chapter.get_chapter_number(), chapter.get_chapter_name());
            println!("   {}", chapter.get_description());
            chapter.run_demo();
        }
        _ => println!("Invalid chapter number. Please enter a number between 1 and 10."),
    }
}

fn show_chapter_list() {
    print_section_header("Chapter Overview");
    
    let chapters = get_chapter_info();
    
    for (i, chapter) in chapters.iter().enumerate() {
        println!("\n📖 Chapter {}: {}", i + 1, chapter.0);
        println!("   Description: {}", chapter.1);
        println!("   Topics: {}", chapter.2);
    }
}

fn show_help() {
    print_section_header("Help & Usage Instructions");
    
    println!("🎯 How to use this learning system:");
    println!("\n1. Interactive Mode (current):");
    println!("   • Navigate through chapters using this menu");
    println!("   • Run individual chapters or all chapters in sequence");
    println!("   • Each chapter includes explanations and runnable examples");
    
    println!("\n2. Command Line Examples:");
    println!("   • Run specific chapter: cargo run --example chapter01_basics");
    println!("   • Build project: cargo build");
    println!("   • Run tests: cargo test");
    
    println!("\n3. Learning Tips:");
    println!("   • Start with Chapter 1 if you're new to Rust");
    println!("   • Chapters 2-4 (Ownership, Borrowing, Lifetimes) are crucial");
    println!("   • Experiment with the code examples");
    println!("   • Read the comments in each chapter for detailed explanations");
    
    println!("\n4. Project Structure:");
    println!("   • src/chapters/ - Chapter implementations");
    println!("   • examples/ - Standalone chapter examples");
    println!("   • README.md - Detailed documentation");
}

fn get_chapter_info() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "Basics",
            "Fundamental Rust syntax and concepts",
            "Variables, data types, functions, control flow"
        ),
        (
            "Ownership",
            "Understanding Rust's ownership system",
            "Ownership rules, move semantics, stack vs heap"
        ),
        (
            "Borrowing",
            "References and borrowing in Rust",
            "Mutable/immutable references, borrowing rules"
        ),
        (
            "Lifetimes",
            "Lifetime annotations and management",
            "Lifetime syntax, elision rules, static lifetimes"
        ),
        (
            "Structs & Enums",
            "Custom data types and pattern matching",
            "Struct definitions, methods, enum variants, match expressions"
        ),
        (
            "Traits",
            "Rust's trait system and polymorphism",
            "Trait definitions, implementations, trait bounds, generics"
        ),
        (
            "Error Handling",
            "Robust error handling patterns",
            "Result type, Option type, error propagation, custom errors"
        ),
        (
            "Collections",
            "Working with Rust collections",
            "Vec, HashMap, String, iterators, functional programming"
        ),
        (
            "Generics",
            "Generic programming in Rust",
            "Generic functions, structs, type parameters, constraints"
        ),
        (
            "Advanced Topics",
            "Advanced Rust features and patterns",
            "Closures, smart pointers, concurrency, unsafe code"
        ),
    ]
}