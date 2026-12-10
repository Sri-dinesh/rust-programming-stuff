// Week 2 - Experiment 3: Rust type casting (the `as` keyword)
// Run with Cargo:  cargo run --bin ex03_type_casting
// Run with rustc:  rustc week2/ex03_type_casting.rs -o /tmp/ex03 && /tmp/ex03

fn main() {
    // Define variables of different types
    let integer_number: i32 = 42;
    let float_number: f64 = 3.14;

    // Type casting: from integer to float
    let float_from_int: f64 = integer_number as f64;

    // Type casting: from float to integer (fractional part is truncated)
    let int_from_float: i32 = float_number as i32;

    println!("Original integer: {}", integer_number);
    println!("Original float: {}", float_number);
    println!("Converted float from integer: {}", float_from_int);
    println!("Converted integer from float: {}", int_from_float);
}
