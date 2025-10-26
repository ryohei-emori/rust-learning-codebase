// Standalone example for Chapter 4: Lifetimes
// Run with: cargo run --example chapter04_lifetimes

use rust_learning_codebase::chapters::chapter04_lifetimes::Chapter04;
use rust_learning_codebase::ChapterDemo;

fn main() {
    let chapter = Chapter04;
    chapter.run_demo();
}