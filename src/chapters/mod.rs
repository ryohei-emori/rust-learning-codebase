// Chapter module declarations
// Each chapter demonstrates specific Rust concepts with practical examples

// Chapter modules - will be implemented in subsequent tasks
pub mod chapter01_basics;
pub mod chapter02_ownership;
pub mod chapter03_borrowing;
pub mod chapter04_lifetimes;
pub mod chapter05_structs_enums;
pub mod chapter06_traits;
pub mod chapter07_error_handling;
pub mod chapter08_collections;
pub mod chapter09_generics;
pub mod chapter10_advanced;

// Re-export all chapters for easy access (will be uncommented as chapters are implemented)
pub use chapter01_basics::*;
pub use chapter02_ownership::*;
pub use chapter03_borrowing::*;
pub use chapter04_lifetimes::*;
pub use chapter05_structs_enums::*;
pub use chapter06_traits::*;
pub use chapter07_error_handling::*;
pub use chapter08_collections::*;
pub use chapter09_generics::*;
pub use chapter10_advanced::*;

/// Chapter information for the learning system
/// This will be used by the main application until individual chapters are implemented
pub fn get_all_chapters() -> Vec<crate::Chapter> {
    vec![
        crate::Chapter::new(1, "Basics".to_string(), "Fundamental Rust syntax and concepts".to_string()),
        crate::Chapter::new(2, "Ownership".to_string(), "Understanding Rust's ownership system".to_string()),
        crate::Chapter::new(3, "Borrowing".to_string(), "References and borrowing in Rust".to_string()),
        crate::Chapter::new(4, "Lifetimes".to_string(), "Lifetime annotations and management".to_string()),
        crate::Chapter::new(5, "Structs & Enums".to_string(), "Custom data types and pattern matching".to_string()),
        crate::Chapter::new(6, "Traits".to_string(), "Rust's trait system and polymorphism".to_string()),
        crate::Chapter::new(7, "Error Handling".to_string(), "Robust error handling patterns".to_string()),
        crate::Chapter::new(8, "Collections".to_string(), "Working with Rust collections".to_string()),
        crate::Chapter::new(9, "Generics".to_string(), "Generic programming in Rust".to_string()),
        crate::Chapter::new(10, "Advanced Topics".to_string(), "Advanced Rust features and patterns".to_string()),
    ]
}