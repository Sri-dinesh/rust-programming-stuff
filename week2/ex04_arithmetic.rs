// Week 2 - Experiment 4: Basic arithmetic operations using arithmetic operators
// Run with Cargo:  cargo run --bin ex04_arithmetic
// Run with rustc:  rustc week2/ex04_arithmetic.rs -o /tmp/ex04 && /tmp/ex04

fn main() {
    // Define two numbers
    let num1: i32 = 10;
    let num2: i32 = 5;

    // Addition
    let sum = num1 + num2;
    println!("Sum: {}", sum);

    // Subtraction
    let difference = num1 - num2;
    println!("Difference: {}", difference);

    // Multiplication
    let product = num1 * num2;
    println!("Product: {}", product);

    // Division (integer division; num2 must not be 0)
    let quotient = num1 / num2;
    println!("Quotient: {}", quotient);

    // Remainder (modulus)
    let remainder = num1 % num2;
    println!("Remainder: {}", remainder);
}
