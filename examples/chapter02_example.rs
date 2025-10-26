// Standalone example for Chapter 2: Ownership System
// Run with: cargo run --example chapter02_ownership

use rust_learning_codebase::chapters::chapter02_ownership::Chapter02;
use rust_learning_codebase::ChapterDemo;

fn main() {
    let chapter = Chapter02;
    chapter.run_demo();
}