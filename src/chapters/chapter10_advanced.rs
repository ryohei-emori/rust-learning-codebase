// Chapter 10: Advanced Topics
// This chapter covers advanced Rust features including:
// - Closures and function pointers
// - Smart pointers (Box, Rc, RefCell)
// - Basic concurrency with threads and channels
// - Unsafe Rust (brief introduction)
// - Macros and metaprogramming

use crate::{ChapterDemo, utils::*};
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

pub struct Chapter10;

impl ChapterDemo for Chapter10 {
    fn run_demo(&self) {
        print_section_header("Chapter 10: Advanced Topics");
        println!("Exploring advanced Rust features for sophisticated programming patterns");
        
        demo_closures();
        demo_smart_pointers();
        demo_concurrency();
        demo_unsafe_rust();
        demo_macros();
        demo_advanced_patterns();
        
        print_section_header("Chapter 10 Complete!");
        println!("Congratulations! You've completed the comprehensive Rust learning journey.");
        println!("You now have the knowledge to build robust, efficient Rust applications.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Advanced Topics"
    }
    
    fn get_description(&self) -> &str {
        "Advanced Rust features including closures, smart pointers, concurrency, and metaprogramming"
    }
    
    fn get_chapter_number(&self) -> u8 {
        10
    }
}

/// Demonstrates closures and function pointers
fn demo_closures() {
    print_subsection_header("Closures and Function Pointers");
    
    print_code_explanation(
        "Closures are anonymous functions that can capture their environment:\n\
        - Three types: Fn, FnMut, FnOnce\n\
        - Can capture variables by reference or value\n\
        - Lazy evaluation and functional programming\n\
        - Function pointers for regular functions"
    );
    
    // Basic closures
    println!("Basic closures:");
    let add_one = |x| x + 1;
    let multiply = |x, y| x * y;
    
    println!("  add_one(5) = {}", add_one(5));
    println!("  multiply(3, 4) = {}", multiply(3, 4));
    
    // Capturing environment
    println!("\nCapturing environment:");
    let factor = 10;
    let scale = |x| x * factor; // Captures factor by reference
    
    println!("  scale(5) = {}", scale(5));
    
    // Move closures
    let name = String::from("Alice");
    let greet = move |greeting| format!("{}, {}!", greeting, name); // Takes ownership
    
    println!("  greet(\"Hello\") = {}", greet("Hello"));
    // println!("  name = {}", name); // Would error: name was moved
    
    // Closures as function parameters
    println!("\nClosures as parameters:");
    let numbers = vec![1, 2, 3, 4, 5];
    
    let doubled = apply_to_all(&numbers, |x| x * 2);
    println!("  Doubled: {:?}", doubled);
    
    let filtered = filter_and_map(&numbers, |&x| x > 2, |x| x * x);
    println!("  Filtered and squared: {:?}", filtered);
    
    // Different closure types
    println!("\nClosure types:");
    
    // Fn: can be called multiple times, borrows immutably
    let fn_closure = |x: i32| x + 1;
    call_fn_closure(&fn_closure);
    call_fn_closure(&fn_closure); // Can call multiple times
    
    // FnMut: can be called multiple times, borrows mutably
    let mut counter = 0;
    let mut fn_mut_closure = |x: i32| {
        counter += 1;
        x + counter
    };
    call_fn_mut_closure(&mut fn_mut_closure);
    call_fn_mut_closure(&mut fn_mut_closure);
    
    // FnOnce: can only be called once, takes ownership
    let owned_string = String::from("Hello");
    let fn_once_closure = move || {
        println!("    FnOnce closure with: {}", owned_string);
        owned_string // Returns ownership, can only be called once
    };
    call_fn_once_closure(fn_once_closure);
    
    // Function pointers
    println!("\nFunction pointers:");
    fn regular_function(x: i32) -> i32 {
        x * 2
    }
    
    let result = call_with_function_pointer(regular_function, 5);
    println!("  Function pointer result: {}", result);
    
    // Returning closures
    println!("\nReturning closures:");
    let multiplier = create_multiplier(3);
    println!("  Multiplier(4) = {}", multiplier(4));
    
    let adder = create_adder(10);
    println!("  Adder(7) = {}", adder(7));
}

fn apply_to_all<F>(numbers: &[i32], f: F) -> Vec<i32> 
where 
    F: Fn(i32) -> i32,
{
    numbers.iter().map(|&x| f(x)).collect()
}

fn filter_and_map<F, G>(numbers: &[i32], filter: F, map: G) -> Vec<i32>
where 
    F: Fn(&i32) -> bool,
    G: Fn(i32) -> i32,
{
    numbers.iter()
        .filter(|&x| filter(x))
        .map(|&x| map(x))
        .collect()
}

fn call_fn_closure<F>(f: &F) 
where 
    F: Fn(i32) -> i32,
{
    let result = f(5);
    println!("    Fn closure result: {}", result);
}

fn call_fn_mut_closure<F>(f: &mut F) 
where 
    F: FnMut(i32) -> i32,
{
    let result = f(5);
    println!("    FnMut closure result: {}", result);
}

fn call_fn_once_closure<F>(f: F) -> String
where 
    F: FnOnce() -> String,
{
    f()
}

fn call_with_function_pointer(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn create_multiplier(factor: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x * factor)
}

fn create_adder(addend: i32) -> impl Fn(i32) -> i32 {
    move |x| x + addend
}

/// Demonstrates smart pointers
fn demo_smart_pointers() {
    print_subsection_header("Smart Pointers");
    
    print_code_explanation(
        "Smart pointers provide additional capabilities beyond regular references:\n\
        - Box<T>: heap allocation and ownership\n\
        - Rc<T>: reference counting for shared ownership\n\
        - RefCell<T>: interior mutability\n\
        - Arc<T>: atomic reference counting for threads"
    );
    
    // Box<T> for heap allocation
    println!("Box<T> for heap allocation:");
    let boxed_value = Box::new(42);
    println!("  Boxed value: {}", boxed_value);
    
    // Recursive data structures with Box
    let list = List::Cons(1, 
        Box::new(List::Cons(2, 
            Box::new(List::Cons(3, 
                Box::new(List::Nil))))));
    
    println!("  Linked list: {:?}", list);
    
    // Rc<T> for shared ownership
    println!("\nRc<T> for shared ownership:");
    let shared_data = Rc::new(vec![1, 2, 3, 4, 5]);
    println!("  Reference count: {}", Rc::strong_count(&shared_data));
    
    let data_ref1 = Rc::clone(&shared_data);
    let _data_ref2 = Rc::clone(&shared_data);
    
    println!("  After cloning: {}", Rc::strong_count(&shared_data));
    println!("  Shared data: {:?}", *shared_data);
    
    drop(data_ref1);
    println!("  After dropping one reference: {}", Rc::strong_count(&shared_data));
    
    // RefCell<T> for interior mutability
    println!("\nRefCell<T> for interior mutability:");
    let mutable_data = RefCell::new(vec![1, 2, 3]);
    
    // Borrow immutably
    {
        let borrowed = mutable_data.borrow();
        println!("  Immutable borrow: {:?}", *borrowed);
    }
    
    // Borrow mutably
    {
        let mut borrowed_mut = mutable_data.borrow_mut();
        borrowed_mut.push(4);
        println!("  After mutable borrow: {:?}", *borrowed_mut);
    }
    
    // Combining Rc and RefCell
    println!("\nCombining Rc and RefCell:");
    let shared_mutable = Rc::new(RefCell::new(vec![1, 2, 3]));
    let reference1 = Rc::clone(&shared_mutable);
    let reference2 = Rc::clone(&shared_mutable);
    
    // Modify through different references
    reference1.borrow_mut().push(4);
    reference2.borrow_mut().push(5);
    
    println!("  Shared mutable data: {:?}", *shared_mutable.borrow());
    
    // Tree structure example
    println!("\nTree structure with smart pointers:");
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(None),
        children: RefCell::new(vec![]),
    });
    
    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(None),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    
    *leaf.parent.borrow_mut() = Some(Rc::downgrade(&branch));
    
    println!("  Leaf parent: {:?}", leaf.parent.borrow().as_ref().map(|p| p.upgrade()));
    println!("  Branch children count: {}", branch.children.borrow().len());
}

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use std::rc::Weak;

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Option<Weak<Node>>>,
    children: RefCell<Vec<Rc<Node>>>,
}

/// Demonstrates basic concurrency
fn demo_concurrency() {
    print_subsection_header("Basic Concurrency");
    
    print_code_explanation(
        "Rust provides safe concurrency primitives:\n\
        - Threads for parallel execution\n\
        - Channels for message passing\n\
        - Arc<T> for shared ownership across threads\n\
        - Mutex<T> for thread-safe mutation"
    );
    
    // Basic thread spawning
    println!("Basic thread spawning:");
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("    Thread: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });
    
    for i in 1..3 {
        println!("  Main: {}", i);
        thread::sleep(Duration::from_millis(1));
    }
    
    handle.join().unwrap();
    println!("  Thread completed");
    
    // Moving data into threads
    println!("\nMoving data into threads:");
    let data = vec![1, 2, 3, 4, 5];
    let handle = thread::spawn(move || {
        println!("    Thread processing: {:?}", data);
        data.iter().sum::<i32>()
    });
    
    let result = handle.join().unwrap();
    println!("  Thread result: {}", result);
    
    // Channels for message passing
    println!("\nChannels for message passing:");
    let (tx, rx) = mpsc::channel();
    
    thread::spawn(move || {
        let messages = vec!["Hello", "from", "the", "thread"];
        
        for msg in messages {
            tx.send(msg).unwrap();
            thread::sleep(Duration::from_millis(1));
        }
    });
    
    for received in rx {
        println!("  Received: {}", received);
    }
    
    // Multiple producers
    println!("\nMultiple producers:");
    let (tx, rx) = mpsc::channel();
    
    for id in 0..3 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            tx_clone.send(format!("Message from thread {}", id)).unwrap();
        });
    }
    drop(tx); // Close the original sender
    
    for received in rx {
        println!("  Received: {}", received);
    }
    
    // Shared state with Arc and Mutex
    println!("\nShared state with Arc and Mutex:");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    
    for _ in 0..5 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("  Final counter value: {}", *counter.lock().unwrap());
    
    // Producer-consumer pattern
    println!("\nProducer-consumer pattern:");
    let (tx, rx) = mpsc::channel();
    
    // Producer
    let producer = thread::spawn(move || {
        for i in 0..5 {
            tx.send(i).unwrap();
            println!("    Produced: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });
    
    // Consumer
    let consumer = thread::spawn(move || {
        while let Ok(value) = rx.recv() {
            println!("    Consumed: {}", value);
            thread::sleep(Duration::from_millis(2));
        }
    });
    
    producer.join().unwrap();
    consumer.join().unwrap();
}

/// Demonstrates unsafe Rust (brief introduction)
fn demo_unsafe_rust() {
    print_subsection_header("Unsafe Rust (Brief Introduction)");
    
    print_code_explanation(
        "Unsafe Rust allows operations that bypass safety checks:\n\
        - Raw pointers and dereferencing\n\
        - Calling unsafe functions\n\
        - Implementing unsafe traits\n\
        - Accessing mutable static variables\n\
        Use sparingly and with great care!"
    );
    
    println!("Unsafe Rust examples (educational only):");
    
    // Raw pointers
    println!("  Raw pointers:");
    let mut num = 5;
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;
    
    unsafe {
        println!("    r1 points to: {}", *r1);
        println!("    r2 points to: {}", *r2);
        
        *r2 = 10;
        println!("    After modification: {}", *r1);
    }
    
    // Unsafe function
    println!("\n  Unsafe functions:");
    unsafe {
        dangerous_function();
    }
    
    // Safe abstraction over unsafe code
    println!("\n  Safe abstraction:");
    let mut data = vec![1, 2, 3, 4, 5];
    let (left, right) = split_at_mut(&mut data, 2);
    println!("    Left: {:?}", left);
    println!("    Right: {:?}", right);
    
    println!("\nImportant notes about unsafe:");
    println!("  - Use only when necessary for performance or FFI");
    println!("  - Encapsulate in safe abstractions");
    println!("  - Document safety invariants");
    println!("  - Prefer safe alternatives when possible");
}

unsafe fn dangerous_function() {
    println!("    This is an unsafe function");
}

fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    
    assert!(mid <= len);
    
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// Demonstrates macros and metaprogramming
fn demo_macros() {
    print_subsection_header("Macros and Metaprogramming");
    
    print_code_explanation(
        "Macros enable metaprogramming in Rust:\n\
        - Code generation at compile time\n\
        - Pattern matching on syntax\n\
        - Declarative macros with macro_rules!\n\
        - Procedural macros for advanced use cases"
    );
    
    // Using built-in macros
    println!("Built-in macros:");
    println!("  println! is a macro");
    vec![1, 2, 3]; // vec! is a macro
    println!("  vec! creates vectors");
    
    // Custom declarative macro
    println!("\nCustom declarative macro:");
    
    // Note: Macros must be defined before use in Rust
    println!("  Macros are defined at the end of this function");
    println!("  They demonstrate various macro patterns");
    
    // Show macro usage conceptually
    println!("  Example macro calls:");
    println!("    say_hello!() -> prints greeting");
    println!("    calculate!(1 + 2 + 3) -> computes sum");
    println!("    hashmap! {{ key => value }} -> creates HashMap");
    
    println!("\nMacro benefits:");
    println!("  - Code generation and reduction of boilerplate");
    println!("  - Compile-time computation");
    println!("  - Domain-specific languages");
    println!("  - Zero-cost abstractions");
}

// Simple macro
macro_rules! say_hello {
    () => {
        println!("  Hello from macro!");
    };
}

// Macro that creates a function
macro_rules! create_function {
    ($func_name:ident) => {
        fn $func_name() {
            println!("  Function {} was created by macro!", stringify!($func_name));
        }
    };
}

// Macro with repetition
macro_rules! calculate {
    ($($x:expr)+) => {
        0 $(+ $x)*
    };
}

// HashMap creation macro
macro_rules! hashmap {
    ($($key:expr => $value:expr),*) => {
        {
            let mut map = std::collections::HashMap::new();
            $(
                map.insert($key, $value);
            )*
            map
        }
    };
}

// Variadic macro
macro_rules! print_all {
    ($($x:expr),*) => {
        print!("  Values: ");
        $(
            print!("{} ", $x);
        )*
        println!();
    };
}

/// Demonstrates advanced patterns and best practices
fn demo_advanced_patterns() {
    print_subsection_header("Advanced Patterns");
    
    print_code_explanation(
        "Advanced Rust patterns for sophisticated applications:\n\
        - Builder pattern for complex construction\n\
        - State pattern with type safety\n\
        - Plugin architecture with trait objects\n\
        - Zero-cost abstractions in practice"
    );
    
    // Builder pattern
    println!("Builder pattern:");
    let server = ServerBuilder::new()
        .host("localhost".to_string())
        .port(8080)
        .max_connections(100)
        .timeout(Duration::from_secs(30))
        .build();
    
    println!("  Built server: {:?}", server);
    
    // State pattern with types
    println!("\nState pattern with type safety:");
    let draft = Post::new();
    let review = draft.add_text("This is my blog post".to_string()).request_review();
    let published = review.approve();
    
    println!("  Published content: {}", published.content());
    
    // Plugin architecture
    println!("\nPlugin architecture:");
    let mut plugin_manager = PluginManager::new();
    plugin_manager.register(Box::new(LoggerPlugin));
    plugin_manager.register(Box::new(MetricsPlugin));
    
    plugin_manager.execute_all("test event");
    
    // Zero-cost abstractions
    println!("\nZero-cost abstractions:");
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    // High-level functional style
    let result: Vec<i32> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0)
        .map(|x| x * x)
        .collect();
    
    println!("  Functional result: {:?}", result);
    
    // Equivalent low-level code (same performance after optimization)
    let mut manual_result = Vec::new();
    for &num in &numbers {
        if num % 2 == 0 {
            manual_result.push(num * num);
        }
    }
    println!("  Manual result: {:?}", manual_result);
    
    println!("\nRust's philosophy:");
    println!("  - Zero-cost abstractions");
    println!("  - Memory safety without garbage collection");
    println!("  - Fearless concurrency");
    println!("  - Practical systems programming");
}

// Builder pattern
#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
    max_connections: u32,
    timeout: Duration,
}

struct ServerBuilder {
    host: Option<String>,
    port: Option<u16>,
    max_connections: Option<u32>,
    timeout: Option<Duration>,
}

impl ServerBuilder {
    fn new() -> Self {
        ServerBuilder {
            host: None,
            port: None,
            max_connections: None,
            timeout: None,
        }
    }
    
    fn host(mut self, host: String) -> Self {
        self.host = Some(host);
        self
    }
    
    fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }
    
    fn max_connections(mut self, max: u32) -> Self {
        self.max_connections = Some(max);
        self
    }
    
    fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
    
    fn build(self) -> Server {
        Server {
            host: self.host.unwrap_or_else(|| "0.0.0.0".to_string()),
            port: self.port.unwrap_or(80),
            max_connections: self.max_connections.unwrap_or(10),
            timeout: self.timeout.unwrap_or(Duration::from_secs(10)),
        }
    }
}

// State pattern with types
struct DraftPost {
    content: String,
}

struct PendingReviewPost {
    content: String,
}

struct PublishedPost {
    content: String,
}

struct Post;

impl Post {
    fn new() -> DraftPost {
        DraftPost {
            content: String::new(),
        }
    }
}

impl DraftPost {
    fn add_text(mut self, text: String) -> Self {
        self.content = text;
        self
    }
    
    fn request_review(self) -> PendingReviewPost {
        PendingReviewPost {
            content: self.content,
        }
    }
}

impl PendingReviewPost {
    fn approve(self) -> PublishedPost {
        PublishedPost {
            content: self.content,
        }
    }
}

impl PublishedPost {
    fn content(&self) -> &str {
        &self.content
    }
}

// Plugin architecture
trait Plugin {
    fn execute(&self, event: &str);
}

struct LoggerPlugin;
struct MetricsPlugin;

impl Plugin for LoggerPlugin {
    fn execute(&self, event: &str) {
        println!("  [LOG] Event: {}", event);
    }
}

impl Plugin for MetricsPlugin {
    fn execute(&self, event: &str) {
        println!("  [METRICS] Recorded event: {}", event);
    }
}

struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    fn new() -> Self {
        PluginManager {
            plugins: Vec::new(),
        }
    }
    
    fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }
    
    fn execute_all(&self, event: &str) {
        for plugin in &self.plugins {
            plugin.execute(event);
        }
    }
}