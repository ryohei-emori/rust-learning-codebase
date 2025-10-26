// Chapter 8: Collections and Iterators
// This chapter covers Rust's collection types and iterator patterns including:
// - Vec<T> for dynamic arrays
// - HashMap<K, V> for key-value storage
// - String and string slices
// - Iterator patterns and functional programming
// - Performance considerations

use crate::{ChapterDemo, utils::*};
use std::collections::HashMap;

pub struct Chapter08;

impl ChapterDemo for Chapter08 {
    fn run_demo(&self) {
        print_section_header("Chapter 8: Collections and Iterators");
        println!("Working with Rust's powerful collection types and iterator patterns");
        
        demo_vectors();
        demo_strings();
        demo_hashmaps();
        demo_iterators();
        demo_functional_programming();
        demo_performance_tips();
        
        print_section_header("Chapter 8 Complete!");
        println!("You've mastered Rust's collections and functional programming patterns.");
        println!("Next: Chapter 9 will cover advanced generics.");
    }
    
    fn get_chapter_name(&self) -> &str {
        "Collections and Iterators"
    }
    
    fn get_description(&self) -> &str {
        "Working with Vec, HashMap, String, iterators, and functional programming patterns"
    }
    
    fn get_chapter_number(&self) -> u8 {
        8
    }
}

/// Demonstrates Vec<T> for dynamic arrays
fn demo_vectors() {
    print_subsection_header("Vectors (Vec<T>)");
    
    print_code_explanation(
        "Vec<T> is a growable array type:\n\
        - Stores elements of the same type\n\
        - Dynamically sized (heap allocated)\n\
        - Provides efficient random access\n\
        - Rich API for manipulation"
    );
    
    // Creating vectors
    println!("Creating vectors:");
    let mut numbers = Vec::new();
    numbers.push(1);
    numbers.push(2);
    numbers.push(3);
    println!("  Created with new(): {:?}", numbers);
    
    let fruits = vec!["apple", "banana", "cherry"];
    println!("  Created with macro: {:?}", fruits);
    
    let zeros = vec![0; 5]; // 5 zeros
    println!("  Created with repeat: {:?}", zeros);
    
    // Accessing elements
    println!("\nAccessing elements:");
    let colors = vec!["red", "green", "blue"];
    
    // Safe access with get()
    match colors.get(1) {
        Some(color) => println!("  colors[1] = {}", color),
        None => println!("  Index 1 out of bounds"),
    }
    
    match colors.get(10) {
        Some(color) => println!("  colors[10] = {}", color),
        None => println!("  Index 10 out of bounds"),
    }
    
    // Direct access (panics if out of bounds)
    println!("  Direct access colors[0] = {}", colors[0]);
    
    // Modifying vectors
    println!("\nModifying vectors:");
    let mut animals = vec!["cat", "dog"];
    println!("  Original: {:?}", animals);
    
    animals.push("bird");
    println!("  After push: {:?}", animals);
    
    if let Some(last) = animals.pop() {
        println!("  Popped: {}, remaining: {:?}", last, animals);
    }
    
    animals.insert(1, "fish");
    println!("  After insert at 1: {:?}", animals);
    
    let removed = animals.remove(0);
    println!("  Removed '{}', remaining: {:?}", removed, animals);
    
    // Vector operations
    println!("\nVector operations:");
    let mut nums = vec![1, 2, 3, 4, 5];
    println!("  Original: {:?}", nums);
    println!("  Length: {}", nums.len());
    println!("  Is empty: {}", nums.is_empty());
    println!("  Capacity: {}", nums.capacity());
    
    nums.extend(vec![6, 7, 8]);
    println!("  After extend: {:?}", nums);
    
    nums.retain(|&x| x % 2 == 0);
    println!("  After retain (even numbers): {:?}", nums);
    
    // Iterating over vectors
    println!("\nIterating over vectors:");
    let data = vec![10, 20, 30, 40];
    
    print!("  By value: ");
    for value in &data {
        print!("{} ", value);
    }
    println!();
    
    print!("  With index: ");
    for (i, value) in data.iter().enumerate() {
        print!("{}:{} ", i, value);
    }
    println!();
}

/// Demonstrates String and string handling
fn demo_strings() {
    print_subsection_header("Strings");
    
    print_code_explanation(
        "Rust has two main string types:\n\
        - String: owned, growable string (heap allocated)\n\
        - &str: string slice (borrowed reference)\n\
        - UTF-8 encoded by default\n\
        - Rich API for manipulation"
    );
    
    // Creating strings
    println!("Creating strings:");
    let mut greeting = String::new();
    greeting.push_str("Hello");
    println!("  Created with new(): '{}'", greeting);
    
    let message = String::from("World");
    println!("  Created with from(): '{}'", message);
    
    let text = "Rust".to_string();
    println!("  Created with to_string(): '{}'", text);
    
    // String operations
    println!("\nString operations:");
    let mut full_message = greeting + ", " + &message + "!";
    println!("  Concatenated: '{}'", full_message);
    
    full_message.push(' ');
    full_message.push_str("How are you?");
    println!("  After push operations: '{}'", full_message);
    
    // String slicing
    println!("\nString slicing:");
    let sample = "Hello, 世界!";
    println!("  Full string: '{}'", sample);
    println!("  First 5 chars: '{}'", &sample[0..5]);
    println!("  Length in bytes: {}", sample.len());
    println!("  Length in chars: {}", sample.chars().count());
    
    // String methods
    println!("\nString methods:");
    let sentence = "  The quick brown fox  ";
    println!("  Original: '{}'", sentence);
    println!("  Trimmed: '{}'", sentence.trim());
    println!("  Uppercase: '{}'", sentence.to_uppercase());
    println!("  Contains 'quick': {}", sentence.contains("quick"));
    println!("  Starts with 'The': {}", sentence.trim().starts_with("The"));
    
    // String splitting and joining
    println!("\nString splitting and joining:");
    let csv_data = "apple,banana,cherry,date";
    let items: Vec<&str> = csv_data.split(',').collect();
    println!("  Split CSV: {:?}", items);
    
    let rejoined = items.join(" | ");
    println!("  Rejoined: '{}'", rejoined);
    
    // Working with characters
    println!("\nWorking with characters:");
    let text = "Rust 🦀";
    
    print!("  Characters: ");
    for ch in text.chars() {
        print!("'{}' ", ch);
    }
    println!();
    
    print!("  Bytes: ");
    for byte in text.bytes() {
        print!("{} ", byte);
    }
    println!();
    
    // String formatting
    println!("\nString formatting:");
    let name = "Alice";
    let age = 30;
    let formatted = format!("Name: {}, Age: {}", name, age);
    println!("  Formatted: '{}'", formatted);
    
    let detailed = format!("Hello, {name}! You are {age} years old.", name=name, age=age);
    println!("  Named parameters: '{}'", detailed);
}

/// Demonstrates HashMap<K, V> for key-value storage
fn demo_hashmaps() {
    print_subsection_header("HashMaps");
    
    print_code_explanation(
        "HashMap<K, V> stores key-value pairs:\n\
        - Keys must implement Hash and Eq traits\n\
        - Provides O(1) average access time\n\
        - Useful for lookups and counting\n\
        - Owns its data by default"
    );
    
    // Creating HashMaps
    println!("Creating HashMaps:");
    let mut scores = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob", 87);
    scores.insert("Charlie", 92);
    println!("  Created with new(): {:?}", scores);
    
    // From vectors
    let teams = vec!["Red", "Blue"];
    let initial_scores = vec![10, 50];
    let team_scores: HashMap<_, _> = teams.iter().zip(initial_scores.iter()).collect();
    println!("  From vectors: {:?}", team_scores);
    
    // Accessing values
    println!("\nAccessing values:");
    match scores.get("Alice") {
        Some(score) => println!("  Alice's score: {}", score),
        None => println!("  Alice not found"),
    }
    
    match scores.get("David") {
        Some(score) => println!("  David's score: {}", score),
        None => println!("  David not found"),
    }
    
    // Iterating over HashMap
    println!("\nIterating over HashMap:");
    for (name, score) in &scores {
        println!("  {}: {}", name, score);
    }
    
    // Updating values
    println!("\nUpdating values:");
    println!("  Before update: {:?}", scores);
    
    // Overwrite
    scores.insert("Alice", 98);
    println!("  After overwrite Alice: {:?}", scores);
    
    // Insert only if key doesn't exist
    scores.entry("David").or_insert(85);
    scores.entry("Alice").or_insert(100); // Won't overwrite
    println!("  After or_insert: {:?}", scores);
    
    // Update based on old value
    let alice_score = scores.entry("Alice").or_insert(0);
    *alice_score += 2;
    println!("  After increment Alice: {:?}", scores);
    
    // Practical example: word counting
    println!("\nWord counting example:");
    let text = "hello world wonderful world hello rust";
    let mut word_count = HashMap::new();
    
    for word in text.split_whitespace() {
        let count = word_count.entry(word).or_insert(0);
        *count += 1;
    }
    
    println!("  Word counts:");
    for (word, count) in &word_count {
        println!("    '{}': {}", word, count);
    }
    
    // HashMap methods
    println!("\nHashMap methods:");
    println!("  Length: {}", scores.len());
    println!("  Is empty: {}", scores.is_empty());
    println!("  Contains key 'Bob': {}", scores.contains_key("Bob"));
    
    if let Some(removed) = scores.remove("Charlie") {
        println!("  Removed Charlie with score: {}", removed);
    }
    println!("  After removal: {:?}", scores);
}

/// Demonstrates iterator patterns
fn demo_iterators() {
    print_subsection_header("Iterators");
    
    print_code_explanation(
        "Iterators provide functional programming patterns:\n\
        - Lazy evaluation (computed on demand)\n\
        - Chainable operations\n\
        - Zero-cost abstractions\n\
        - Rich API for data transformation"
    );
    
    // Creating iterators
    println!("Creating iterators:");
    let numbers = vec![1, 2, 3, 4, 5];
    
    // iter() creates iterator over references
    let _iter1 = numbers.iter();
    println!("  iter() over references");
    
    // into_iter() creates iterator over owned values
    let numbers_copy = numbers.clone();
    let _iter2 = numbers_copy.into_iter();
    println!("  into_iter() over owned values");
    
    // iter_mut() creates iterator over mutable references
    let mut numbers_mut = numbers.clone();
    let _iter3 = numbers_mut.iter_mut();
    println!("  iter_mut() over mutable references");
    
    // Basic iterator operations
    println!("\nBasic iterator operations:");
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    // Collecting results
    let doubled: Vec<i32> = data.iter().map(|x| x * 2).collect();
    println!("  Doubled: {:?}", doubled);
    
    let evens: Vec<&i32> = data.iter().filter(|&&x| x % 2 == 0).collect();
    println!("  Even numbers: {:?}", evens);
    
    // Chaining operations
    let processed: Vec<i32> = data
        .iter()
        .filter(|&&x| x > 3)
        .map(|x| x * x)
        .collect();
    println!("  Filtered and squared: {:?}", processed);
    
    // Consuming adaptors
    println!("\nConsuming adaptors:");
    let sum: i32 = data.iter().sum();
    println!("  Sum: {}", sum);
    
    let product: i32 = data.iter().product();
    println!("  Product: {}", product);
    
    let max = data.iter().max();
    println!("  Max: {:?}", max);
    
    let min = data.iter().min();
    println!("  Min: {:?}", min);
    
    // Finding elements
    println!("\nFinding elements:");
    let found = data.iter().find(|&&x| x > 7);
    println!("  First > 7: {:?}", found);
    
    let position = data.iter().position(|&x| x == 5);
    println!("  Position of 5: {:?}", position);
    
    let any_large = data.iter().any(|&x| x > 8);
    println!("  Any > 8: {}", any_large);
    
    let all_positive = data.iter().all(|&x| x > 0);
    println!("  All positive: {}", all_positive);
    
    // Advanced iterator patterns
    println!("\nAdvanced iterator patterns:");
    
    // enumerate() adds indices
    let indexed: Vec<(usize, &i32)> = data.iter().enumerate().collect();
    println!("  With indices: {:?}", indexed);
    
    // zip() combines iterators
    let letters = vec!['a', 'b', 'c', 'd'];
    let paired: Vec<(&i32, &char)> = data.iter().zip(letters.iter()).collect();
    println!("  Zipped: {:?}", paired);
    
    // take() and skip()
    let first_three: Vec<&i32> = data.iter().take(3).collect();
    println!("  First 3: {:?}", first_three);
    
    let skip_two: Vec<&i32> = data.iter().skip(2).collect();
    println!("  Skip 2: {:?}", skip_two);
    
    // fold() for custom accumulation
    let concatenated = data.iter().fold(String::new(), |acc, &x| {
        if acc.is_empty() {
            x.to_string()
        } else {
            format!("{}-{}", acc, x)
        }
    });
    println!("  Folded to string: {}", concatenated);
}

/// Demonstrates functional programming patterns
fn demo_functional_programming() {
    print_subsection_header("Functional Programming");
    
    print_code_explanation(
        "Functional programming with iterators:\n\
        - Immutable data transformations\n\
        - Composable operations\n\
        - Readable and expressive code\n\
        - Performance benefits from lazy evaluation"
    );
    
    // Data processing pipeline
    println!("Data processing pipeline:");
    let sales_data = vec![
        ("Alice", vec![100, 200, 150]),
        ("Bob", vec![80, 120, 90]),
        ("Charlie", vec![200, 180, 220]),
        ("Diana", vec![150, 160, 140]),
    ];
    
    // Calculate total sales per person
    let total_sales: Vec<(&str, i32)> = sales_data
        .iter()
        .map(|(name, sales)| (*name, sales.iter().sum()))
        .collect();
    
    println!("  Total sales:");
    for (name, total) in &total_sales {
        println!("    {}: {}", name, total);
    }
    
    // Find top performers (> 400 total sales)
    let top_performers: Vec<&str> = total_sales
        .iter()
        .filter(|(_, total)| *total > 400)
        .map(|(name, _)| *name)
        .collect();
    
    println!("  Top performers (>400): {:?}", top_performers);
    
    // Complex data transformation
    println!("\nComplex data transformation:");
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    let result: Vec<String> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0)           // Keep even numbers
        .map(|x| x * x)                      // Square them
        .filter(|&x| x > 10)                // Keep if > 10
        .map(|x| format!("Value: {}", x))    // Format as strings
        .collect();
    
    println!("  Processed numbers: {:?}", result);
    
    // Working with nested data
    println!("\nWorking with nested data:");
    let departments = vec![
        ("Engineering", vec!["Alice", "Bob", "Charlie"]),
        ("Marketing", vec!["Diana", "Eve"]),
        ("Sales", vec!["Frank", "Grace", "Henry"]),
    ];
    
    // Flatten to get all employees
    let all_employees: Vec<&str> = departments
        .iter()
        .flat_map(|(_, employees)| employees.iter())
        .cloned()
        .collect();
    
    println!("  All employees: {:?}", all_employees);
    
    // Count employees per department
    let employee_counts: Vec<(&str, usize)> = departments
        .iter()
        .map(|(dept, employees)| (*dept, employees.len()))
        .collect();
    
    println!("  Employee counts:");
    for (dept, count) in employee_counts {
        println!("    {}: {}", dept, count);
    }
    
    // Grouping and aggregation
    println!("\nGrouping and aggregation:");
    let transactions = vec![
        ("food", 25.50),
        ("transport", 12.00),
        ("food", 18.75),
        ("entertainment", 45.00),
        ("transport", 8.50),
        ("food", 32.25),
    ];
    
    // Group by category and sum
    let mut category_totals = HashMap::new();
    for (category, amount) in transactions {
        *category_totals.entry(category).or_insert(0.0) += amount;
    }
    
    println!("  Category totals:");
    for (category, total) in &category_totals {
        println!("    {}: ${:.2}", category, total);
    }
    
    // Find most expensive category
    if let Some((category, amount)) = category_totals
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap()) {
        println!("  Most expensive category: {} (${:.2})", category, amount);
    }
}

/// Demonstrates performance considerations
fn demo_performance_tips() {
    print_subsection_header("Performance Tips");
    
    print_code_explanation(
        "Performance considerations for collections:\n\
        - Iterator chains are zero-cost abstractions\n\
        - Prefer iterators over index-based loops\n\
        - Use appropriate collection types\n\
        - Consider memory allocation patterns"
    );
    
    println!("Performance tips:");
    
    // Efficient iteration
    println!("  1. Use iterators instead of indexing:");
    let data = vec![1, 2, 3, 4, 5];
    
    // Good: iterator (zero-cost)
    let sum1: i32 = data.iter().sum();
    println!("    Iterator sum: {}", sum1);
    
    // Less efficient: manual indexing
    let mut sum2 = 0;
    for i in 0..data.len() {
        sum2 += data[i];
    }
    println!("    Manual sum: {}", sum2);
    
    // Pre-allocate when size is known
    println!("  2. Pre-allocate collections when possible:");
    let _vec_with_capacity: Vec<i32> = Vec::with_capacity(1000);
    println!("    Created Vec with capacity 1000");
    
    // Choose appropriate collection type
    println!("  3. Choose the right collection:");
    println!("    - Vec<T>: ordered data, frequent appends");
    println!("    - HashMap<K,V>: key-value lookups");
    println!("    - BTreeMap<K,V>: sorted key-value pairs");
    println!("    - HashSet<T>: unique values, fast membership tests");
    
    // Avoid unnecessary allocations
    println!("  4. Avoid unnecessary allocations:");
    let text = "hello world";
    
    // Good: work with string slices
    let words: Vec<&str> = text.split_whitespace().collect();
    println!("    String slices: {:?}", words);
    
    // Less efficient: convert to owned strings
    let owned_words: Vec<String> = text.split_whitespace().map(|s| s.to_string()).collect();
    println!("    Owned strings: {:?}", owned_words);
    
    // Lazy evaluation benefits
    println!("  5. Leverage lazy evaluation:");
    let large_range = 1..1_000_000;
    
    // Only processes what's needed
    let first_even = large_range
        .filter(|x| x % 2 == 0)
        .take(1)
        .collect::<Vec<_>>();
    
    println!("    First even from large range: {:?}", first_even);
    
    println!("\nCollection performance characteristics:");
    println!("  Vec<T>:");
    println!("    - Access: O(1)");
    println!("    - Push/Pop: O(1) amortized");
    println!("    - Insert/Remove: O(n)");
    
    println!("  HashMap<K,V>:");
    println!("    - Access: O(1) average");
    println!("    - Insert/Remove: O(1) average");
    println!("    - Iteration: O(n)");
    
    println!("  BTreeMap<K,V>:");
    println!("    - Access: O(log n)");
    println!("    - Insert/Remove: O(log n)");
    println!("    - Ordered iteration: O(n)");
}