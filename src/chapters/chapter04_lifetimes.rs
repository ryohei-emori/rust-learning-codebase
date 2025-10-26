// Chapter 4: Lifetimes
// This chapter covers lifetime annotations and management including:
// - Lifetime annotations syntax
// - Lifetime elision rules
// - Static lifetimes
// - Lifetime parameters in structs and functions

use crate::{ChapterDemo, utils::*};

pub struct Chapter04;

impl ChapterDemo for Chapter04 {
    fn run_demo(&self) {
        print_section_header("Chapter 4: Lifetimes");
        println!("Understanding lifetime annotations and advanced reference management");
        
        demo_lifetime_basics();
        demo_lifetime_annotations();
        demo_lifetime_elision();
        demo_static_lifetimes();
        demo_struct_lifetimes();
        
        print_section_header("Chapter 4 Complete!");
        println!("You've mastered lifetimes - one of Rust's most advanced concepts.");
        println!("Next: Chapter 5 will cover structs and enums for custom data types.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Lifetimes"
    }
    
    fn get_description(&self) -> &str {
        "Understanding lifetime annotations, elision rules, and advanced reference management"
    }
    
    fn get_chapter_number(&self) -> u8 {
        4
    }
}

/// Demonstrates basic lifetime concepts
fn demo_lifetime_basics() {
    print_subsection_header("Lifetime Basics");
    
    print_code_explanation(
        "Lifetimes ensure references are valid as long as needed:\n\
        - Every reference has a lifetime\n\
        - Usually inferred by the compiler\n\
        - Sometimes need explicit annotations\n\
        - Prevent dangling references at compile time"
    );
    
    println!("Basic lifetime concepts:");
    
    // Simple case - compiler can infer lifetimes
    let string1 = String::from("hello");
    let string2 = String::from("world");
    
    let result = longest_simple(&string1, &string2);
    println!("  Longest string: {}", result);
    
    // Demonstrating lifetime scope
    let outer_string = String::from("outer scope");
    {
        let inner_string = String::from("inner scope");
        let result = longest_simple(&outer_string, &inner_string);
        println!("  Result in inner scope: {}", result);
    } // inner_string dropped here, but that's OK because result doesn't escape
    
    println!("  Outer string still valid: {}", outer_string);
    
    // Why lifetimes matter
    println!("\nWhy lifetimes matter:");
    println!("  - Prevent use-after-free bugs");
    println!("  - Ensure memory safety without garbage collection");
    println!("  - Enable zero-cost abstractions");
}

// Simple function where compiler can infer lifetimes
fn longest_simple<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// Demonstrates explicit lifetime annotations
fn demo_lifetime_annotations() {
    print_subsection_header("Lifetime Annotations");
    
    print_code_explanation(
        "Explicit lifetime annotations when compiler needs help:\n\
        - Syntax: 'a, 'b, 'static (apostrophe + name)\n\
        - Describes relationships between lifetimes\n\
        - Doesn't change how long references live\n\
        - Just tells compiler how lifetimes relate"
    );
    
    println!("Functions with lifetime annotations:");
    
    let string1 = String::from("long string is long");
    let string2 = String::from("short");
    
    let result = longest(&string1, &string2);
    println!("  Longest: {}", result);
    
    // Demonstrating lifetime relationships
    let first = String::from("first");
    {
        let second = String::from("second");
        let result = longest(&first, &second);
        println!("  Result: {}", result);
        // result's lifetime is tied to the shorter of first and second
    }
    
    // Multiple lifetime parameters
    let text = String::from("Hello, world!");
    let word = String::from("world");
    let result = first_word_or_default_fixed(&text, &word);
    println!("  First word or default: {}", result);
    
    // Lifetime annotations in complex scenarios
    println!("\nComplex lifetime scenarios:");
    let data = vec!["apple", "banana", "cherry"];
    let search_term = "ban";
    
    if let Some(found) = find_in_list(&data, search_term) {
        println!("  Found: {}", found);
    } else {
        println!("  Not found");
    }
}

// Function requiring explicit lifetime annotations
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Function with multiple lifetime parameters (demonstration - won't compile)
// fn first_word_or_default<'a, 'b>(text: &'a str, default: &'b str) -> &'a str {
//     match text.split_whitespace().next() {
//         Some(word) => word,
//         None => default, // This won't compile! Different lifetimes
//     }
// }

// Corrected version
fn first_word_or_default_fixed<'a>(text: &'a str, default: &'a str) -> &'a str {
    match text.split_whitespace().next() {
        Some(word) => word,
        None => default,
    }
}

// Function with lifetime annotations and generics
fn find_in_list<'a>(list: &'a [&str], search: &str) -> Option<&'a str> {
    for &item in list {
        if item.contains(search) {
            return Some(item);
        }
    }
    None
}

/// Demonstrates lifetime elision rules
fn demo_lifetime_elision() {
    print_subsection_header("Lifetime Elision Rules");
    
    print_code_explanation(
        "Lifetime elision rules let you omit lifetime annotations:\n\
        1. Each parameter gets its own lifetime\n\
        2. If one input lifetime, output gets that lifetime\n\
        3. If multiple inputs but one is &self, output gets &self's lifetime\n\
        Otherwise, explicit annotations required"
    );
    
    println!("Functions using elision rules:");
    
    // Rule 1 & 2: One input parameter
    let text = "hello world";
    let first = first_word(text); // Elision: fn first_word<'a>(s: &'a str) -> &'a str
    println!("  First word: {}", first);
    
    // Rule 3: Method with &self
    let sentence = Sentence::new("The quick brown fox");
    let words = sentence.get_words(); // Elision works with &self
    println!("  Words: {:?}", words);
    
    // When elision doesn't work (multiple inputs, no &self)
    let _s1 = "hello";
    let _s2 = "world";
    // This would need explicit lifetimes: longest(s1, s2)
    
    println!("\nElision rules summary:");
    println!("  Rule 1: Each input parameter gets its own lifetime");
    println!("  Rule 2: One input → output gets same lifetime");
    println!("  Rule 3: &self input → output gets &self's lifetime");
    println!("  Otherwise: explicit annotations required");
}

// Function using elision rule 1 & 2
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}

// Struct for demonstrating method elision
struct Sentence {
    text: String,
}

impl Sentence {
    fn new(text: &str) -> Self {
        Sentence {
            text: text.to_string(),
        }
    }
    
    // Elision rule 3: &self input
    fn get_words(&self) -> Vec<&str> {
        self.text.split_whitespace().collect()
    }
    
    fn get_first_word(&self) -> &str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}

/// Demonstrates static lifetimes
fn demo_static_lifetimes() {
    print_subsection_header("Static Lifetimes");
    
    print_code_explanation(
        "Static lifetime 'static:\n\
        - Lives for entire program duration\n\
        - String literals have 'static lifetime\n\
        - Can be stored in static variables\n\
        - Use sparingly - often not what you want"
    );
    
    println!("Static lifetime examples:");
    
    // String literals have 'static lifetime
    let static_str: &'static str = "I live for the entire program!";
    println!("  Static string: {}", static_str);
    
    // Static variables
    static GLOBAL_MESSAGE: &str = "I'm a global static variable";
    println!("  Global static: {}", GLOBAL_MESSAGE);
    
    // Function returning static reference
    let message = get_static_message();
    println!("  Static message: {}", message);
    
    // When 'static is required
    let stored_reference = store_static_reference();
    println!("  Stored reference: {}", stored_reference);
    
    println!("\nStatic lifetime considerations:");
    println!("  - Use for truly global data");
    println!("  - String literals are automatically 'static");
    println!("  - Don't use 'static just to make compiler happy");
    println!("  - Consider if you really need data to live forever");
}

fn get_static_message() -> &'static str {
    "This message has static lifetime"
}

// Function that requires 'static lifetime
fn store_static_reference() -> &'static str {
    static STORED: &str = "Stored with static lifetime";
    STORED
}

/// Demonstrates lifetimes in structs
fn demo_struct_lifetimes() {
    print_subsection_header("Lifetimes in Structs");
    
    print_code_explanation(
        "Structs with references need lifetime annotations:\n\
        - Struct cannot outlive the data it references\n\
        - Lifetime parameters on struct definition\n\
        - All references in struct must be valid\n\
        - Enables zero-copy data structures"
    );
    
    println!("Structs with lifetime parameters:");
    
    // Struct holding a reference
    let text = String::from("The quick brown fox jumps over the lazy dog");
    let excerpt = ImportantExcerpt {
        part: &text[4..9], // "quick"
    };
    
    println!("  Excerpt: {}", excerpt.part);
    println!("  Level: {}", excerpt.level());
    
    // Multiple references in struct
    let title = String::from("Rust Programming");
    let author = String::from("The Rust Team");
    
    let book = Book {
        title: &title,
        author: &author,
        pages: 500,
    };
    
    println!("  Book: {} by {}, {} pages", book.title, book.author, book.pages);
    
    // Struct with multiple lifetime parameters
    let content = String::from("Chapter 1: Getting Started");
    let summary = String::from("Introduction to Rust");
    
    let chapter = Chapter {
        title: &content[0..9], // "Chapter 1"
        content: &content,
        summary: &summary,
    };
    
    println!("  Chapter: {}", chapter.title);
    println!("  Summary: {}", chapter.summary);
    
    println!("\nStruct lifetime benefits:");
    println!("  - Zero-copy data structures");
    println!("  - Memory efficient");
    println!("  - Compile-time safety guarantees");
}

// Struct with lifetime parameter
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    
    // Method with lifetime elision
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}

// Struct with multiple references (same lifetime)
struct Book<'a> {
    title: &'a str,
    author: &'a str,
    pages: u32,
}

// Struct with multiple lifetime parameters
struct Chapter<'a, 'b> {
    title: &'a str,
    content: &'a str,
    summary: &'b str,
}