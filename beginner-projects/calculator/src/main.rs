//! Project 1 — Command-Line Calculator
//!
//! Reads two numbers and an operator (+, -, *, /) from stdin, then prints the
//! result. Run it with:
//!
//!     cargo run
//!
//! Concepts: variables, functions, `match`, parsing text into numbers, and
//! turning errors into values with `Result`.

use std::io;

fn main() {
    // `main` cannot return a `Result`, so we call `run()` and print whatever
    // error it hands back. This keeps the happy path in `run()` free of noise.
    if let Err(message) = run() {
        // Print errors on stderr so they do not get mixed into normal output.
        eprintln!("Error: {message}");
    }
}

/// Does the actual work.
///
/// `Result<(), String>` means one of two things:
///   - `Ok(())`      : it worked, and there is nothing to return
///   - `Err(String)` : it failed, with a message for the user
///
/// The `?` operator after a call means: "if this returned `Err`, return early
/// with that error". It is the single most important error-handling tool in
/// Rust, and it is why none of the code below needs `unwrap()`.
fn run() -> Result<(), String> {
    let a = read_number("Enter the first number:")?;
    let operator = read_operator()?;
    let b = read_number("Enter the second number:")?;

    let result = calculate(a, operator, b)?;

    println!("{a} {operator} {b} = {result}");
    Ok(())
}

/// Prints a prompt, then reads one line from stdin.
///
/// Note that we take the user's text as a `String` and only parse it later.
/// Text from a human is never trustworthy, so the type stays `String` until
/// something has actually validated it.
fn read_line(prompt: &str) -> Result<String, String> {
    println!("{prompt}");

    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|error| format!("could not read input: {error}"))?;

    // `trim()` removes the newline (and any accidental spaces) from the end.
    Ok(line.trim().to_string())
}

/// Reads one number.
///
/// `parse::<f64>()` returns a `Result`, so there are two outcomes: `Ok(1.5)`
/// or an `Err`. `map_err` lets us replace the technical parse error with a
/// message that makes sense to a person.
fn read_number(prompt: &str) -> Result<f64, String> {
    let line = read_line(prompt)?;
    line.parse::<f64>()
        .map_err(|_| format!("\"{line}\" is not a valid number"))
}

/// Reads an operator and rejects anything we do not support.
///
/// We return the operator as a `char` so that `calculate` can `match` on it.
fn read_operator() -> Result<char, String> {
    let line = read_line("Enter an operator (+, -, *, /):")?;
    match line.as_str() {
        "+" => Ok('+'),
        "-" => Ok('-'),
        "*" => Ok('*'),
        "/" => Ok('/'),
        _ => Err(format!("\"{line}\" is not a valid operator")),
    }
}

/// Applies the operator to the two numbers.
///
/// Returning `Result` here (instead of just `f64`) lets us report division by
/// zero. Without the check, `a / 0.0` would quietly produce `inf`, which is
/// not an error in floating point but is almost never what a user wants.
fn calculate(a: f64, operator: char, b: f64) -> Result<f64, String> {
    match operator {
        '+' => Ok(a + b),
        '-' => Ok(a - b),
        '*' => Ok(a * b),
        // A match guard (`if b == 0.0`) lets one arm handle a special case
        // before the general `/` arm below catches everything else.
        '/' if b == 0.0 => Err("cannot divide by zero".to_string()),
        '/' => Ok(a / b),
        _ => Err(format!("unsupported operator: {operator}")),
    }
}
