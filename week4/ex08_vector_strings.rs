// Week 4 - Experiment 8: Vector of strings - access elements, display in sorted order
// Run with Cargo:  cargo run --bin ex08_vector_strings
// Run with rustc:  rustc week4/ex08_vector_strings.rs -o /tmp/ex08 && /tmp/ex08

fn main() {
    // Create a vector of strings
    let mut strings = vec!["apple", "banana", "orange", "grape", "kiwi"];

    // Accessing elements
    println!("Original vector:");
    for string in &strings {
        println!("{}", string);
    }

    // Accessing elements by index also works, e.g. strings[0] is "apple".

    // Sort the vector
    strings.sort();

    // Display elements in sorted order
    println!("\nSorted vector:");
    for string in &strings {
        println!("{}", string);
    }
}
