// Chapter 9: Advanced Generics
// This chapter covers advanced generic programming including:
// - Generic functions, structs, and enums
// - Type parameters and constraints
// - Associated types vs generic parameters
// - Where clauses and complex bounds
// - Generic implementations and specialization

use crate::{ChapterDemo, utils::*};
use std::fmt::{Debug, Display};
use std::ops::Add;

pub struct Chapter09;

impl ChapterDemo for Chapter09 {
    fn run_demo(&self) {
        print_section_header("Chapter 9: Advanced Generics");
        println!("Mastering generic programming for flexible and reusable code");
        
        demo_basic_generics();
        demo_generic_constraints();
        demo_associated_types();
        demo_where_clauses();
        demo_generic_implementations();
        demo_advanced_patterns();
        
        print_section_header("Chapter 9 Complete!");
        println!("You've mastered advanced generic programming in Rust.");
        println!("Next: Chapter 10 will cover advanced Rust features.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Advanced Generics"
    }
    
    fn get_description(&self) -> &str {
        "Advanced generic programming including type parameters, constraints, and complex bounds"
    }
    
    fn get_chapter_number(&self) -> u8 {
        9
    }
}

/// Demonstrates basic generic functions, structs, and enums
fn demo_basic_generics() {
    print_subsection_header("Basic Generics");
    
    print_code_explanation(
        "Generics enable code reuse across different types:\n\
        - Type parameters with <T> syntax\n\
        - Work with any type that meets constraints\n\
        - Zero-cost abstractions (monomorphization)\n\
        - Compile-time type safety"
    );
    
    // Generic functions
    println!("Generic functions:");
    
    let int_result = largest_generic(&[1, 5, 3, 9, 2]);
    println!("  Largest integer: {}", int_result);
    
    let char_result = largest_generic(&['a', 'z', 'm', 'q']);
    println!("  Largest char: {}", char_result);
    
    let float_result = largest_generic(&[1.5, 3.2, 2.8, 4.1]);
    println!("  Largest float: {}", float_result);
    
    // Generic structs
    println!("\nGeneric structs:");
    
    let int_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.0 };
    let mixed_point = MixedPoint { x: 5, y: 4.0 };
    
    println!("  Integer point: {:?}", int_point);
    println!("  Float point: {:?}", float_point);
    println!("  Mixed point: {:?}", mixed_point);
    
    // Generic methods
    println!("\nGeneric methods:");
    println!("  Distance from origin (int): {:.2}", int_point.distance_from_origin());
    println!("  Distance from origin (float): {:.2}", float_point.distance_from_origin());
    
    let distance = int_point.distance_to(&Point { x: 1, y: 1 });
    println!("  Distance between points: {:.2}", distance);
    
    // Generic enums
    println!("\nGeneric enums:");
    
    let success: Result<i32, String> = Ok(42);
    let failure: Result<i32, String> = Err("Something went wrong".to_string());
    
    println!("  Success result: {:?}", success);
    println!("  Failure result: {:?}", failure);
    
    let some_value: Option<&str> = Some("Hello");
    let no_value: Option<&str> = None;
    
    println!("  Some value: {:?}", some_value);
    println!("  No value: {:?}", no_value);
    
    // Custom generic enum
    let pair = Pair::Both(10, "hello");
    let left_only: Pair<i32, &str> = Pair::Left(42);
    let right_only: Pair<i32, &str> = Pair::Right("world");
    
    println!("  Pair both: {:?}", pair);
    println!("  Pair left: {:?}", left_only);
    println!("  Pair right: {:?}", right_only);
}

// Generic function
fn largest_generic<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

// Generic struct with single type parameter
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Generic struct with multiple type parameters
#[derive(Debug)]
struct MixedPoint<T, U> {
    x: T,
    y: U,
}

// Generic implementations
impl<T> Point<T> 
where 
    T: Copy + Add<Output = T> + Into<f64>
{
    fn distance_from_origin(&self) -> f64 {
        let x_f64: f64 = self.x.into();
        let y_f64: f64 = self.y.into();
        (x_f64 * x_f64 + y_f64 * y_f64).sqrt()
    }
    
    fn distance_to(&self, other: &Point<T>) -> f64 {
        let dx: f64 = (self.x + other.x).into();
        let dy: f64 = (self.y + other.y).into();
        (dx * dx + dy * dy).sqrt()
    }
}

// Custom generic enum
#[derive(Debug)]
enum Pair<T, U> {
    Both(T, U),
    Left(T),
    Right(U),
}

/// Demonstrates generic constraints and trait bounds
fn demo_generic_constraints() {
    print_subsection_header("Generic Constraints");
    
    print_code_explanation(
        "Generic constraints specify what traits types must implement:\n\
        - Single bounds: T: Trait\n\
        - Multiple bounds: T: Trait1 + Trait2\n\
        - Lifetime bounds: T: 'a\n\
        - Enable calling trait methods on generic types"
    );
    
    // Single trait bound
    println!("Single trait bound:");
    let numbers = vec![1, 2, 3, 4, 5];
    print_and_return(&numbers);
    
    let text = "Hello, World!";
    print_and_return(&text);
    
    // Multiple trait bounds
    println!("\nMultiple trait bounds:");
    let comparable_items = vec![1, 5, 3, 9, 2];
    let max_item = find_max(&comparable_items);
    println!("  Maximum item: {:?}", max_item);
    
    // Trait bounds in struct definitions
    println!("\nTrait bounds in structs:");
    let container = Container::new(42);
    container.display_and_debug();
    
    let string_container = Container::new("Hello".to_string());
    string_container.display_and_debug();
    
    // Conditional implementations
    println!("\nConditional implementations:");
    let _wrapper1 = Wrapper(vec![1, 2, 3]);
    let wrapper2 = Wrapper("Hello, World!");
    
    // This works because i32 implements Display
    println!("  Wrapper with Display: {}", wrapper2);
    
    // Demonstrating trait bounds with lifetimes
    println!("\nTrait bounds with lifetimes:");
    let text1 = "Hello";
    let text2 = "World";
    let longer = longest_with_announcement(text1, text2, "Comparing strings");
    println!("  Longer string: {}", longer);
    
    // Complex trait bounds
    println!("\nComplex trait bounds:");
    let calculator = Calculator::new();
    let result = calculator.add_and_display(5, 3);
    println!("  Calculator result: {}", result);
}

// Function with single trait bound
fn print_and_return<T: Debug>(item: &T) -> &T {
    println!("  Debug: {:?}", item);
    item
}

// Function with multiple trait bounds
fn find_max<T: PartialOrd + Debug + Copy>(items: &[T]) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    
    let mut max = items[0];
    for &item in items {
        if item > max {
            max = item;
        }
    }
    Some(max)
}

// Struct with trait bounds
struct Container<T: Display + Debug> {
    value: T,
}

impl<T: Display + Debug> Container<T> {
    fn new(value: T) -> Self {
        Container { value }
    }
    
    fn display_and_debug(&self) {
        println!("  Display: {}", self.value);
        println!("  Debug: {:?}", self.value);
    }
}

// Conditional implementation
struct Wrapper<T>(T);

impl<T: Display> Display for Wrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Wrapper({})", self.0)
    }
}

// Function with lifetime and trait bounds
fn longest_with_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str 
where 
    T: Display,
{
    println!("  Announcement: {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Complex trait bounds example
struct Calculator;

impl Calculator {
    fn new() -> Self {
        Calculator
    }
    
    fn add_and_display<T>(&self, a: T, b: T) -> T 
    where 
        T: Add<Output = T> + Display + Copy,
    {
        let result = a + b;
        println!("  {} + {} = {}", a, b, result);
        result
    }
}

/// Demonstrates associated types vs generic parameters
fn demo_associated_types() {
    print_subsection_header("Associated Types");
    
    print_code_explanation(
        "Associated types vs generic parameters:\n\
        - Associated types: one concrete type per implementation\n\
        - Generic parameters: multiple possible types\n\
        - Associated types reduce complexity\n\
        - Used extensively in standard library"
    );
    
    // Iterator with associated types
    println!("Iterator with associated types:");
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("  Doubled: {:?}", doubled);
    
    // Custom iterator implementation
    println!("\nCustom iterator:");
    let counter = Counter::new();
    let first_five: Vec<usize> = counter.take(5).collect();
    println!("  First five from counter: {:?}", first_five);
    
    // Associated types in traits
    println!("\nAssociated types in traits:");
    let int_container = IntContainer { value: 42 };
    let string_container = StringContainer { value: "Hello".to_string() };
    
    println!("  Int container item: {}", int_container.get_item());
    println!("  String container item: {}", string_container.get_item());
    
    // Comparing with generic version
    println!("\nComparing with generic parameters:");
    let generic_container = GenericContainer::new(100);
    println!("  Generic container: {}", generic_container.get::<i32>());
    
    // Graph example with associated types
    println!("\nGraph with associated types:");
    let mut simple_graph = SimpleGraph::new();
    simple_graph.add_edge(1, 2);
    simple_graph.add_edge(2, 3);
    simple_graph.add_edge(1, 3);
    
    println!("  Graph has {} nodes", simple_graph.node_count());
    println!("  Graph has {} edges", simple_graph.edge_count());
}

// Custom iterator with associated type
struct Counter {
    current: usize,
}

impl Counter {
    fn new() -> Counter {
        Counter { current: 0 }
    }
}

impl Iterator for Counter {
    type Item = usize; // Associated type
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.current < 10 {
            let current = self.current;
            self.current += 1;
            Some(current)
        } else {
            None
        }
    }
}

// Trait with associated type
trait Container2 {
    type Item;
    
    fn get_item(&self) -> &Self::Item;
}

struct IntContainer {
    value: i32,
}

impl Container2 for IntContainer {
    type Item = i32;
    
    fn get_item(&self) -> &Self::Item {
        &self.value
    }
}

struct StringContainer {
    value: String,
}

impl Container2 for StringContainer {
    type Item = String;
    
    fn get_item(&self) -> &Self::Item {
        &self.value
    }
}

// Generic version for comparison
struct GenericContainer<T> {
    value: T,
}

impl<T> GenericContainer<T> {
    fn new(value: T) -> Self {
        GenericContainer { value }
    }
    
    fn get<U>(&self) -> &T {
        &self.value
    }
}

// Graph trait with associated types
trait Graph {
    type Node;
    type Edge;
    
    fn add_edge(&mut self, from: Self::Node, to: Self::Node);
    fn node_count(&self) -> usize;
    fn edge_count(&self) -> usize;
}

struct SimpleGraph {
    edges: Vec<(i32, i32)>,
    nodes: std::collections::HashSet<i32>,
}

impl SimpleGraph {
    fn new() -> Self {
        SimpleGraph {
            edges: Vec::new(),
            nodes: std::collections::HashSet::new(),
        }
    }
}

impl Graph for SimpleGraph {
    type Node = i32;
    type Edge = (i32, i32);
    
    fn add_edge(&mut self, from: Self::Node, to: Self::Node) {
        self.edges.push((from, to));
        self.nodes.insert(from);
        self.nodes.insert(to);
    }
    
    fn node_count(&self) -> usize {
        self.nodes.len()
    }
    
    fn edge_count(&self) -> usize {
        self.edges.len()
    }
}

/// Demonstrates where clauses for complex bounds
fn demo_where_clauses() {
    print_subsection_header("Where Clauses");
    
    print_code_explanation(
        "Where clauses improve readability of complex bounds:\n\
        - Move trait bounds after function signature\n\
        - Enable more complex constraints\n\
        - Better for multiple type parameters\n\
        - Required for some advanced patterns"
    );
    
    // Simple where clause
    println!("Simple where clause:");
    let result = process_data(vec![1, 2, 3, 4, 5]);
    println!("  Processed data: {:?}", result);
    
    // Complex where clause
    println!("\nComplex where clause:");
    let processor = DataProcessor::new();
    let numbers = vec![1, 2, 3, 4, 5];
    let strings = vec!["a", "b", "c"];
    
    processor.process_two_collections(&numbers, &strings);
    
    // Where clause with associated types
    println!("\nWhere clause with associated types:");
    let mut collector = Collector::new();
    collector.add_items(vec![1, 2, 3]);
    collector.add_items(vec![4, 5, 6]);
    println!("  Collected items: {:?}", collector.get_all());
    
    // Conditional implementations with where
    println!("\nConditional implementations:");
    let smart_wrapper = SmartWrapper::new(42);
    smart_wrapper.smart_display();
    
    let string_wrapper = SmartWrapper::new("Hello".to_string());
    string_wrapper.smart_display();
}

// Function with where clause
fn process_data<T>(data: Vec<T>) -> Vec<String> 
where 
    T: Display + Debug + Clone,
{
    data.iter()
        .map(|item| format!("Item: {} (Debug: {:?})", item, item))
        .collect()
}

// Struct with complex where clause
struct DataProcessor;

impl DataProcessor {
    fn new() -> Self {
        DataProcessor
    }
    
    fn process_two_collections<T, U>(&self, first: &[T], second: &[U])
    where 
        T: Display + Clone,
        U: Debug + Clone,
    {
        println!("  First collection:");
        for item in first {
            println!("    Display: {}", item);
        }
        
        println!("  Second collection:");
        for item in second {
            println!("    Debug: {:?}", item);
        }
    }
}

// Where clause with associated types
struct Collector<T> {
    items: Vec<T>,
}

impl<T> Collector<T> {
    fn new() -> Self {
        Collector { items: Vec::new() }
    }
    
    fn add_items<I>(&mut self, items: I) 
    where 
        I: IntoIterator<Item = T>,
    {
        self.items.extend(items);
    }
    
    fn get_all(&self) -> &Vec<T> {
        &self.items
    }
}

// Conditional implementation with where
struct SmartWrapper<T> {
    value: T,
}

impl<T> SmartWrapper<T> {
    fn new(value: T) -> Self {
        SmartWrapper { value }
    }
}

impl<T> SmartWrapper<T> 
where 
    T: Display + Debug,
{
    fn smart_display(&self) {
        println!("  Smart display: {}", self.value);
        println!("  Smart debug: {:?}", self.value);
    }
}

/// Demonstrates generic implementations and specialization patterns
fn demo_generic_implementations() {
    print_subsection_header("Generic Implementations");
    
    print_code_explanation(
        "Generic implementations provide flexible behavior:\n\
        - Implement traits for generic types\n\
        - Conditional implementations based on bounds\n\
        - Blanket implementations for all types\n\
        - Specialization patterns (limited in stable Rust)"
    );
    
    // Generic implementations
    println!("Generic implementations:");
    let pair1 = GenericPair::new(1, 2);
    let pair2 = GenericPair::new("hello", "world");
    
    println!("  Integer pair: {:?}", pair1);
    println!("  String pair: {:?}", pair2);
    
    // Conditional methods
    println!("\nConditional methods:");
    let comparable_pair = GenericPair::new(5, 3);
    if let Some(larger) = comparable_pair.larger() {
        println!("  Larger value: {}", larger);
    }
    
    // Blanket implementations
    println!("\nBlanket implementations:");
    let wrapper = DisplayWrapper(42);
    println!("  Display wrapper: {}", wrapper);
    
    let debug_wrapper = DisplayWrapper(vec![1, 2, 3]);
    println!("  Debug wrapper: {:?}", debug_wrapper);
    
    // Multiple implementations for different constraints
    println!("\nMultiple implementations:");
    let math_container = MathContainer::new(10);
    println!("  Math container value: {}", math_container.get_value());
    println!("  Doubled: {}", math_container.double());
    println!("  Added to 5: {}", math_container.add(5));
}

// Generic struct with multiple implementations
#[derive(Debug)]
struct GenericPair<T> {
    first: T,
    second: T,
}

impl<T> GenericPair<T> {
    fn new(first: T, second: T) -> Self {
        GenericPair { first, second }
    }
}

// Conditional implementation
impl<T: PartialOrd + Copy> GenericPair<T> {
    fn larger(&self) -> Option<T> {
        if self.first >= self.second {
            Some(self.first)
        } else {
            Some(self.second)
        }
    }
}

// Blanket implementation example
struct DisplayWrapper<T>(T);

impl<T: Display> Display for DisplayWrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DisplayWrapper({})", self.0)
    }
}

impl<T: Debug> Debug for DisplayWrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DisplayWrapper({:?})", self.0)
    }
}

// Multiple implementations for different constraints
struct MathContainer<T> {
    value: T,
}

impl<T> MathContainer<T> {
    fn new(value: T) -> Self {
        MathContainer { value }
    }
    
    fn get_value(&self) -> &T {
        &self.value
    }
}

impl<T: Copy + Add<Output = T>> MathContainer<T> {
    fn double(&self) -> T {
        self.value + self.value
    }
    
    fn add(&self, other: T) -> T {
        self.value + other
    }
}

/// Demonstrates advanced generic patterns
fn demo_advanced_patterns() {
    print_subsection_header("Advanced Patterns");
    
    print_code_explanation(
        "Advanced generic programming patterns:\n\
        - Higher-ranked trait bounds (HRTB)\n\
        - Generic associated types (GATs)\n\
        - Type-level programming patterns\n\
        - Zero-sized types (ZSTs) as markers"
    );
    
    // Phantom types for type safety
    println!("Phantom types for type safety:");
    let meters = Distance::<Meters>::new(100.0);
    let feet = Distance::<Feet>::new(328.0);
    
    println!("  Distance in meters: {:.1}", meters.value());
    println!("  Distance in feet: {:.1}", feet.value());
    
    // Convert between units
    let converted_feet = meters.to_feet();
    println!("  Meters to feet: {:.1}", converted_feet.value());
    
    // State machines with phantom types
    println!("\nState machines with phantom types:");
    let connection = Connection::<Disconnected>::new();
    println!("  Created disconnected connection");
    
    let connected = connection.connect();
    println!("  Connected to server");
    
    let authenticated = connected.authenticate("user", "pass");
    println!("  Authenticated user");
    
    let _disconnected = authenticated.disconnect();
    println!("  Disconnected from server");
    
    // Builder pattern with generics
    println!("\nBuilder pattern with generics:");
    let config = ConfigBuilder::new()
        .host("localhost".to_string())
        .port(8080)
        .timeout(30)
        .build();
    
    println!("  Built config: {:?}", config);
    
    // Type-level computations (simplified)
    println!("\nType-level programming:");
    let _list = TypeList::<i32, TypeList<String, End>>::new();
    println!("  Created heterogeneous type list");
    
    // Zero-sized types as markers
    println!("\nZero-sized type markers:");
    let sorted_vec = SortedVec::<i32>::new();
    println!("  Created sorted vector (size: {})", std::mem::size_of_val(&sorted_vec));
    
    let _marker = Marker::<String>::new();
    println!("  Created marker (size: {})", std::mem::size_of::<Marker<String>>());
}

// Phantom types for units
use std::marker::PhantomData;

struct Meters;
struct Feet;

struct Distance<Unit> {
    value: f64,
    _marker: PhantomData<Unit>,
}

impl<Unit> Distance<Unit> {
    fn new(value: f64) -> Self {
        Distance {
            value,
            _marker: PhantomData,
        }
    }
    
    fn value(&self) -> f64 {
        self.value
    }
}

impl Distance<Meters> {
    fn to_feet(self) -> Distance<Feet> {
        Distance::new(self.value * 3.28084)
    }
}

impl Distance<Feet> {
    fn to_meters(self) -> Distance<Meters> {
        Distance::new(self.value / 3.28084)
    }
}

// State machine with phantom types
struct Disconnected;
struct Connected;
struct Authenticated;

struct Connection<State> {
    _state: PhantomData<State>,
}

impl Connection<Disconnected> {
    fn new() -> Self {
        Connection { _state: PhantomData }
    }
    
    fn connect(self) -> Connection<Connected> {
        Connection { _state: PhantomData }
    }
}

impl Connection<Connected> {
    fn authenticate(self, _user: &str, _pass: &str) -> Connection<Authenticated> {
        Connection { _state: PhantomData }
    }
    
    fn disconnect(self) -> Connection<Disconnected> {
        Connection { _state: PhantomData }
    }
}

impl Connection<Authenticated> {
    fn disconnect(self) -> Connection<Disconnected> {
        Connection { _state: PhantomData }
    }
}

// Builder pattern with generics
#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    timeout: u32,
}

struct ConfigBuilder {
    host: Option<String>,
    port: Option<u16>,
    timeout: Option<u32>,
}

impl ConfigBuilder {
    fn new() -> Self {
        ConfigBuilder {
            host: None,
            port: None,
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
    
    fn timeout(mut self, timeout: u32) -> Self {
        self.timeout = Some(timeout);
        self
    }
    
    fn build(self) -> Config {
        Config {
            host: self.host.unwrap_or_else(|| "localhost".to_string()),
            port: self.port.unwrap_or(80),
            timeout: self.timeout.unwrap_or(10),
        }
    }
}

// Type-level programming (simplified example)
struct End;

struct TypeList<Head, Tail> {
    _head: PhantomData<Head>,
    _tail: PhantomData<Tail>,
}

impl<Head, Tail> TypeList<Head, Tail> {
    fn new() -> Self {
        TypeList {
            _head: PhantomData,
            _tail: PhantomData,
        }
    }
}

// Zero-sized types as markers
struct SortedVec<T> {
    _marker: PhantomData<T>,
}

impl<T> SortedVec<T> {
    fn new() -> Self {
        SortedVec { _marker: PhantomData }
    }
}

struct Marker<T> {
    _marker: PhantomData<T>,
}

impl<T> Marker<T> {
    fn new() -> Self {
        Marker { _marker: PhantomData }
    }
}