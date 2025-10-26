// Rust Learning Codebase Library
// Core interfaces and types for the chapter-based learning system

pub mod chapters;

/// Trait that all chapter modules must implement
/// Provides a consistent interface for running demonstrations
pub trait ChapterDemo {
    /// Run the chapter's demonstration code
    fn run_demo(&self);
    
    /// Get the human-readable name of the chapter
    fn get_chapter_name(&self) -> &str;
    
    /// Get a description of what this chapter teaches
    fn get_description(&self) -> &str;
    
    /// Get the chapter number for ordering
    fn get_chapter_number(&self) -> u8;
}

/// Represents a chapter in the learning system
#[derive(Debug, Clone)]
pub struct Chapter {
    pub id: u8,
    pub name: String,
    pub description: String,
    pub demo_functions: Vec<String>, // Function names for reference
}

impl Chapter {
    /// Create a new chapter
    pub fn new(id: u8, name: String, description: String) -> Self {
        Self {
            id,
            name,
            description,
            demo_functions: Vec::new(),
        }
    }
    
    /// Add a demo function name to this chapter
    pub fn add_demo_function(&mut self, function_name: String) {
        self.demo_functions.push(function_name);
    }
}

/// Represents an individual demo example within a chapter
#[derive(Debug, Clone)]
pub struct DemoExample {
    pub title: String,
    pub description: String,
    pub code_explanation: String,
    pub expected_output: Option<String>,
}

impl DemoExample {
    /// Create a new demo example
    pub fn new(
        title: String,
        description: String,
        code_explanation: String,
        expected_output: Option<String>,
    ) -> Self {
        Self {
            title,
            description,
            code_explanation,
            expected_output,
        }
    }
}

/// Utility functions for formatting output
pub mod utils {
    /// Print a formatted section header
    pub fn print_section_header(title: &str) {
        println!("\n{}", "=".repeat(60));
        println!("  {}", title);
        println!("{}", "=".repeat(60));
    }
    
    /// Print a formatted subsection header
    pub fn print_subsection_header(title: &str) {
        println!("\n{}", "-".repeat(40));
        println!("  {}", title);
        println!("{}", "-".repeat(40));
    }
    
    /// Print code explanation with formatting
    pub fn print_code_explanation(explanation: &str) {
        println!("\n📝 Explanation:");
        println!("{}", explanation);
    }
    
    /// Print expected output with formatting
    pub fn print_expected_output(output: &str) {
        println!("\n✅ Expected Output:");
        println!("{}", output);
    }
    
    /// Print a separator line
    pub fn print_separator() {
        println!("{}", "-".repeat(40));
    }
}