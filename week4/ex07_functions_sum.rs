// Week 4 - Experiment 7: Functions in Rust - sum of two numbers passed as parameters
// Run with Cargo:  cargo run --bin ex07_functions_sum
// Run with rustc:  rustc week4/ex07_functions_sum.rs -o /tmp/ex07 && /tmp/ex07

// Takes two parameters and returns their sum.
// The last expression (no semicolon) is the return value.
fn sum_of_two_numbers(num1: i32, num2: i32) -> i32 {
    num1 + num2
}

fn main() {
    let number1 = 10;
    let number2 = 20;

    let sum = sum_of_two_numbers(number1, number2);

    println!("Sum of {} and {} is {}", number1, number2, sum);
}
