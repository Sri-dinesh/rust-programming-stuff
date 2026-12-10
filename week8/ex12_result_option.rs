// Week 8 - Experiment 12: Result enum and Option enum
// Run with Cargo:  cargo run --bin ex12_result_option
// Run with rustc:  rustc week8/ex12_result_option.rs -o /tmp/ex12 && /tmp/ex12
//
// Note: this program creates `example.txt` in the current directory if it
// does not exist yet, so the Ok(_) branch can be seen on any first run.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Reads a file and returns a Result containing the file content or an error.
fn read_file_contents(filename: &str) -> Result<String, io::Error> {
    let mut file = File::open(filename)?; // `?` returns early if there's an error
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn main() {
    // ----- Option enum -----
    let mut optional_value: Option<i32> = Some(5);
    println!("Value: {:?}", optional_value);

    // Unwrapping Option
    let unwrapped_value = optional_value.unwrap(); // Unwrapping Some variant
    println!("Unwrapped Value: {}", unwrapped_value);

    // Changing to None
    optional_value = None;
    println!("Value: {:?}", optional_value);

    // Unwrapping None would panic:
    //   optional_value.unwrap(); // uncommenting this line will cause a panic
    // The safe recoverable alternative is unwrap_or / match:
    println!(
        "unwrap_or(0) on None gives: {}",
        optional_value.unwrap_or(0)
    );
    match optional_value {
        Some(value) => println!("Some value: {}", value),
        None => println!("No value (None)"),
    }

    // ----- Result enum -----
    let filename = "example.txt";
    if !Path::new(filename).exists() {
        // Create a sample file so the Ok branch below is exercised.
        std::fs::write(filename, "Hello from example.txt\n")
            .expect("failed to create sample example.txt");
    }

    let file_contents_result = read_file_contents(filename);
    match file_contents_result {
        Ok(contents) => println!("File contents: {}", contents),
        Err(err) => println!("Error reading file: {}", err),
    }
}
