// Chapter 6: Traits
// This chapter covers Rust's trait system including:
// - Trait definitions and implementations
// - Default implementations
// - Trait bounds and generics
// - Trait objects and dynamic dispatch
// - Operator overloading

use crate::{ChapterDemo, utils::*};
use std::fmt;

pub struct Chapter06;

impl ChapterDemo for Chapter06 {
    fn run_demo(&self) {
        print_section_header("Chapter 6: Traits");
        println!("Understanding Rust's trait system for shared behavior and polymorphism");
        
        demo_basic_traits();
        demo_default_implementations();
        demo_trait_bounds();
        demo_trait_objects();
        demo_operator_overloading();
        demo_advanced_traits();
        
        print_section_header("Chapter 6 Complete!");
        println!("You've mastered Rust's trait system for polymorphism and code reuse.");
        println!("Next: Chapter 7 will cover error handling patterns.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Traits"
    }
    
    fn get_description(&self) -> &str {
        "Rust's trait system including definitions, implementations, bounds, and dynamic dispatch"
    }
    
    fn get_chapter_number(&self) -> u8 {
        6
    }
}

/// Demonstrates basic trait definitions and implementations
fn demo_basic_traits() {
    print_subsection_header("Basic Traits");
    
    print_code_explanation(
        "Traits define shared behavior:\n\
        - Similar to interfaces in other languages\n\
        - Define method signatures that types must implement\n\
        - Enable polymorphism and code reuse\n\
        - Can be implemented for any type"
    );
    
    // Using traits with different types
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };
    
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from("The Pittsburgh Penguins once again are the best hockey team in the NHL."),
    };
    
    println!("Summary trait implementations:");
    println!("  Tweet: {}", tweet.summarize());
    println!("  Article: {}", article.summarize());
    
    // Using traits as parameters
    notify(&tweet);
    notify(&article);
    
    // Multiple trait implementations
    let book = Book {
        title: String::from("The Rust Programming Language"),
        author: String::from("Steve Klabnik and Carol Nichols"),
        pages: 552,
    };
    
    println!("\nMultiple trait implementations:");
    println!("  Book summary: {}", book.summarize());
    println!("  Book display: {}", book);
}

// Define a trait
trait Summary {
    fn summarize(&self) -> String;
}

// Implement trait for Tweet
struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

// Implement trait for NewsArticle
struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

// Function that takes any type implementing Summary
fn notify(item: &impl Summary) {
    println!("  Breaking news! {}", item.summarize());
}

// Book struct for multiple trait implementations
struct Book {
    title: String,
    author: String,
    pages: u32,
}

impl Summary for Book {
    fn summarize(&self) -> String {
        format!("{} by {} ({} pages)", self.title, self.author, self.pages)
    }
}

impl fmt::Display for Book {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "\"{}\" by {}", self.title, self.author)
    }
}

/// Demonstrates default trait implementations
fn demo_default_implementations() {
    print_subsection_header("Default Implementations");
    
    print_code_explanation(
        "Traits can provide default implementations:\n\
        - Types can use default behavior or override it\n\
        - Default methods can call other trait methods\n\
        - Enables flexible trait design\n\
        - Reduces code duplication"
    );
    
    // Using default implementation
    let blog_post = BlogPost {
        title: String::from("My First Blog Post"),
        content: String::from("This is the content of my blog post..."),
        author: String::from("Jane Doe"),
    };
    
    println!("Default implementation:");
    println!("  Blog post: {}", blog_post.summarize());
    println!("  Author info: {}", blog_post.author_info());
    
    // Custom implementation overriding default
    let social_post = SocialPost {
        platform: String::from("Twitter"),
        content: String::from("Just learned about Rust traits! 🦀"),
        likes: 42,
        shares: 7,
    };
    
    println!("\nCustom implementation:");
    println!("  Social post: {}", social_post.summarize());
    println!("  Author info: {}", social_post.author_info());
    
    // Calling default methods
    println!("\nDefault method behavior:");
    println!("  Blog post summary_with_author: {}", blog_post.summary_with_author());
    println!("  Social post summary_with_author: {}", social_post.summary_with_author());
}

// Trait with default implementation
trait Summarizable {
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
    
    fn author_info(&self) -> String {
        String::from("Unknown author")
    }
    
    // Default method that calls other trait methods
    fn summary_with_author(&self) -> String {
        format!("{} - {}", self.summarize(), self.author_info())
    }
}

struct BlogPost {
    title: String,
    content: String,
    author: String,
}

impl Summarizable for BlogPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.title, &self.content[0..50.min(self.content.len())])
    }
    
    fn author_info(&self) -> String {
        format!("by {}", self.author)
    }
}

struct SocialPost {
    platform: String,
    content: String,
    likes: u32,
    shares: u32,
}

impl Summarizable for SocialPost {
    fn summarize(&self) -> String {
        format!("{} on {}: {} likes, {} shares", 
                self.content, self.platform, self.likes, self.shares)
    }
    
    // Uses default author_info implementation
}

/// Demonstrates trait bounds and generic constraints
fn demo_trait_bounds() {
    print_subsection_header("Trait Bounds");
    
    print_code_explanation(
        "Trait bounds constrain generic types:\n\
        - Specify what traits a generic type must implement\n\
        - Enable calling trait methods on generic parameters\n\
        - Multiple bounds with + syntax\n\
        - Where clauses for complex bounds"
    );
    
    // Generic function with trait bounds
    let numbers = vec![1, 5, 3, 9, 2];
    let largest_num = largest(&numbers);
    println!("Largest number: {}", largest_num);
    
    let chars = vec!['y', 'm', 'a', 'q'];
    let largest_char = largest(&chars);
    println!("Largest char: {}", largest_char);
    
    // Multiple trait bounds
    let point1 = Point { x: 1.0, y: 2.0 };
    let point2 = Point { x: 3.0, y: 4.0 };
    
    println!("\nMultiple trait bounds:");
    compare_and_display(&point1, &point2);
    
    // Conditional trait implementations
    let wrapper1 = Wrapper(42);
    let wrapper2 = Wrapper("hello world");
    
    println!("\nConditional implementations:");
    println!("  Number wrapper: {}", wrapper1);
    println!("  String wrapper: {}", wrapper2);
    
    // Using where clauses
    let data = ComplexData {
        value: String::from("complex"),
        metadata: 42,
    };
    
    process_complex_data(&data);
}

// Generic function with trait bound
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

// Multiple trait bounds
#[derive(Debug, PartialEq, PartialOrd)]
struct Point {
    x: f64,
    y: f64,
}

fn compare_and_display<T: PartialOrd + fmt::Debug>(a: &T, b: &T) {
    if a > b {
        println!("  {:?} is greater than {:?}", a, b);
    } else if a < b {
        println!("  {:?} is less than {:?}", a, b);
    } else {
        println!("  {:?} is equal to {:?}", a, b);
    }
}

// Conditional trait implementation
struct Wrapper<T>(T);

impl<T: fmt::Display> fmt::Display for Wrapper<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Wrapper({})", self.0)
    }
}

// Note: This implementation would conflict with the generic one above
// impl<T: fmt::Debug> fmt::Display for Wrapper<Vec<T>> {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         write!(f, "Wrapper({:?})", self.0)
//     }
// }

// Where clauses for complex bounds
struct ComplexData<T> {
    value: T,
    metadata: i32,
}

fn process_complex_data<T>(data: &ComplexData<T>) 
where 
    T: fmt::Display + Clone,
{
    let cloned_value = data.value.clone();
    println!("  Processing: {} (metadata: {})", cloned_value, data.metadata);
}

/// Demonstrates trait objects and dynamic dispatch
fn demo_trait_objects() {
    print_subsection_header("Trait Objects");
    
    print_code_explanation(
        "Trait objects enable dynamic dispatch:\n\
        - Store different types that implement the same trait\n\
        - Runtime polymorphism with dyn keyword\n\
        - Stored behind pointers (Box, &, Rc, etc.)\n\
        - Slight runtime cost but great flexibility"
    );
    
    // Vector of trait objects
    let shapes: Vec<Box<dyn Drawable>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rectangle { width: 10.0, height: 20.0 }),
        Box::new(Triangle { base: 8.0, height: 12.0 }),
    ];
    
    println!("Drawing shapes with trait objects:");
    for shape in &shapes {
        shape.draw();
        println!("    Area: {:.2}", shape.area());
    }
    
    // Trait objects as function parameters
    println!("\nUsing trait objects as parameters:");
    let circle = Circle { radius: 3.0 };
    let rectangle = Rectangle { width: 6.0, height: 8.0 };
    
    draw_shape(&circle);
    draw_shape(&rectangle);
    
    // Returning trait objects
    println!("\nReturning trait objects:");
    let random_shape = create_random_shape(true);
    random_shape.draw();
    
    let another_shape = create_random_shape(false);
    another_shape.draw();
}

// Trait for drawable objects
trait Drawable {
    fn draw(&self);
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

impl Drawable for Circle {
    fn draw(&self) {
        println!("  Drawing a circle with radius {}", self.radius);
    }
    
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Drawable for Rectangle {
    fn draw(&self) {
        println!("  Drawing a rectangle {}x{}", self.width, self.height);
    }
    
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Drawable for Triangle {
    fn draw(&self) {
        println!("  Drawing a triangle with base {} and height {}", self.base, self.height);
    }
    
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }
}

fn draw_shape(shape: &dyn Drawable) {
    shape.draw();
}

fn create_random_shape(is_circle: bool) -> Box<dyn Drawable> {
    if is_circle {
        Box::new(Circle { radius: 4.0 })
    } else {
        Box::new(Rectangle { width: 5.0, height: 7.0 })
    }
}

/// Demonstrates operator overloading with traits
fn demo_operator_overloading() {
    print_subsection_header("Operator Overloading");
    
    print_code_explanation(
        "Operator overloading through traits:\n\
        - Implement standard library traits (Add, Sub, etc.)\n\
        - Enable natural syntax for custom types\n\
        - Consistent with Rust's philosophy\n\
        - Many operators available for overloading"
    );
    
    // Basic arithmetic operators
    let v1 = Vector2D { x: 1.0, y: 2.0 };
    let v2 = Vector2D { x: 3.0, y: 4.0 };
    
    let sum = v1 + v2;
    println!("Vector addition: {:?}", sum);
    
    let v3 = Vector2D { x: 5.0, y: 6.0 };
    let difference = v3 - v1;
    println!("Vector subtraction: {:?}", difference);
    
    // Comparison operators
    let p1 = Point2D { x: 1, y: 2 };
    let p2 = Point2D { x: 1, y: 2 };
    let p3 = Point2D { x: 3, y: 4 };
    
    println!("\nComparison operators:");
    println!("  p1 == p2: {}", p1 == p2);
    println!("  p1 == p3: {}", p1 == p3);
    println!("  p1 < p3: {}", p1 < p3);
    
    // Index operator
    let mut matrix = Matrix::new();
    matrix[(0, 0)] = 1.0;
    matrix[(1, 1)] = 2.0;
    
    println!("\nIndex operator:");
    println!("  matrix[0,0]: {}", matrix[(0, 0)]);
    println!("  matrix[1,1]: {}", matrix[(1, 1)]);
}

use std::ops::{Add, Sub, Index, IndexMut};

#[derive(Debug, Copy, Clone)]
struct Vector2D {
    x: f64,
    y: f64,
}

impl Add for Vector2D {
    type Output = Vector2D;
    
    fn add(self, other: Vector2D) -> Vector2D {
        Vector2D {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Vector2D {
    type Output = Vector2D;
    
    fn sub(self, other: Vector2D) -> Vector2D {
        Vector2D {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Point2D {
    x: i32,
    y: i32,
}

impl PartialOrd for Point2D {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Point2D {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.x * self.x + self.y * self.y).cmp(&(other.x * other.x + other.y * other.y))
    }
}

struct Matrix {
    data: [[f64; 2]; 2],
}

impl Matrix {
    fn new() -> Self {
        Matrix { data: [[0.0; 2]; 2] }
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;
    
    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.data[row][col]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        &mut self.data[row][col]
    }
}

/// Demonstrates advanced trait patterns
fn demo_advanced_traits() {
    print_subsection_header("Advanced Trait Patterns");
    
    print_code_explanation(
        "Advanced trait patterns:\n\
        - Associated types vs generic parameters\n\
        - Supertraits (trait inheritance)\n\
        - Newtype pattern for external trait implementation\n\
        - Trait disambiguation"
    );
    
    // Associated types
    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter().sum();
    println!("Iterator with associated types - sum: {}", sum);
    
    // Supertraits
    let person = Person {
        name: String::from("Alice"),
        age: 30,
    };
    
    println!("\nSupertraits:");
    println!("  Person: {}", person); // Display trait
    person.print_outline(); // From Outline trait
    
    // Newtype pattern
    let wrapper = DisplayWrapper(vec![1, 2, 3, 4, 5]);
    println!("\nNewtype pattern: {}", wrapper);
    
    // Trait disambiguation
    let dog = Dog;
    println!("\nTrait disambiguation:");
    println!("  Default fly: {}", dog.fly());
    println!("  Pilot fly: {}", Pilot::fly(&dog));
    println!("  Wizard fly: {}", Wizard::fly(&dog));
    
    // Fully qualified syntax
    println!("  Baby name: {}", <Dog as Animal>::baby_name());
}

// Associated types example
trait Iterator2 {
    type Item; // Associated type
    
    fn next(&mut self) -> Option<Self::Item>;
}

// Supertraits
trait Outline: fmt::Display {
    fn print_outline(&self) {
        println!("*** {} ***", self);
    }
}

struct Person {
    name: String,
    age: u32,
}

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} (age {})", self.name, self.age)
    }
}

impl Outline for Person {
    fn print_outline(&self) {
        println!("=== {} ===", self);
    }
}

// Newtype pattern
struct DisplayWrapper(Vec<i32>);

impl fmt::Display for DisplayWrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(", "))
    }
}

// Trait disambiguation
trait Pilot {
    fn fly(&self) -> String;
}

trait Wizard {
    fn fly(&self) -> String;
}

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Pilot for Dog {
    fn fly(&self) -> String {
        "Flying a plane".to_string()
    }
}

impl Wizard for Dog {
    fn fly(&self) -> String {
        "Flying with magic".to_string()
    }
}

impl Dog {
    fn fly(&self) -> String {
        "A dog can't fly".to_string()
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        "puppy".to_string()
    }
}