// Week 8 - Experiment 13: Data movement and ownership rules in Rust
// Run with Cargo:  cargo run --bin ex13_ownership_movement
// Run with rustc:  rustc week8/ex13_ownership_movement.rs -o /tmp/ex13 && /tmp/ex13

fn main() {
    // Example 1: Moving ownership
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2
                 // println!("s1: {}", s1); // Compile error: s1 has been moved
    println!("s2: {}", s2);

    // Example 2: Cloning data
    let s3 = String::from("world");
    let s4 = s3.clone(); // Cloning creates a new owner with its own copy
    println!("s3: {}", s3); // Still valid: we cloned, not moved
    println!("s4: {}", s4);

    // Example 3: Borrowing data (immutable reference)
    let s5 = String::from("foo");
    let len = calculate_length(&s5); // Borrowing s5 rather than moving it
    println!("Length of '{}': {}", s5, len);

    // Example 4: Mutable borrowing
    let mut s6 = String::from("bar");
    change_string(&mut s6); // Mutably borrowing s6
    println!("Modified s6: {}", s6);

    // Ownership rules demonstrated above:
    //   1. Each value has exactly one owner variable.
    //   2. There can only be one owner at a time (assignment moves ownership).
    //   3. When the owner goes out of scope, the value is dropped (freed).
    // Borrowing rules (checked at compile time):
    //   * any number of immutable references, OR
    //   * exactly one mutable reference, at any given time.
}

// Function to calculate the length of a string without taking ownership
fn calculate_length(s: &String) -> usize {
    s.len()
}

// Function to modify a string without taking ownership
fn change_string(s: &mut String) {
    s.push_str(", modified");
}
