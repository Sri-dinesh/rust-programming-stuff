//! Project 2 — Guessing Game
//!
//! The program picks a random number between 1 and 100 and you guess until you
//! find it. Run it with:
//!
//!     cargo run
//!
//! Concepts: `loop`, comparing values with `Ordering`, converting text to a
//! number, the `rand` crate, and `Result`/`Option` basics.

use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    // `rand::rng()` gives us the thread-local random number generator.
    // `random_range(1..=100)` is an *inclusive* range, so 100 is possible.
    let secret = rand::rng().random_range(1..=100);

    println!("I'm thinking of a number between 1 and 100.");
    println!("Guess as many times as you need. Press Ctrl+C to quit.\n");

    // `attempts` is a mutable variable: `mut` is required before we can
    // change it with `+=`.
    let mut attempts = 0;

    // `loop` repeats forever until something `break`s out of it.
    loop {
        // Bad input should not end the game. `continue` skips to the next
        // round of the loop, which is much friendlier than exiting.
        let guess = match read_guess() {
            Ok(number) => number,
            Err(message) => {
                println!("{message}");
                continue;
            }
        };

        attempts += 1;

        // `guess.cmp(&secret)` returns an `Ordering`: Less, Greater or Equal.
        // Matching on that is clearer than three separate `if` statements.
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You got it in {attempts} attempts!");
                break;
            }
        }
    }
}

/// Reads one guess and turns it into a number.
///
/// Returning `Result<u32, String>` keeps the decision about bad input in
/// `main`: this function only reports what went wrong, it does not decide how
/// the game should react. `u32` is an unsigned integer, so a negative guess
/// like `-5` fails to parse, which is exactly what we want.
fn read_guess() -> Result<u32, String> {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|error| format!("could not read input: {error}"))?;

    let text = line.trim();
    text.parse::<u32>()
        .map_err(|_| format!("\"{text}\" is not a whole number — try again"))
}
