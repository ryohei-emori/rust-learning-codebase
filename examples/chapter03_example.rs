// Standalone example for Chapter 3: Borrowing and References
// Run with: cargo run --example chapter03_borrowing

use rust_learning_codebase::chapters::chapter03_borrowing::Chapter03;
use rust_learning_codebase::ChapterDemo;

fn main() {
    let chapter = Chapter03;
    chapter.run_demo();
}