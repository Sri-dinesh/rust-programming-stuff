// Week 7 - Experiment 11: Recoverable errors using panic!, unwrap and expect
// Run with Cargo:  cargo run --bin ex11_panic_and_recoverable_errors
// Run with rustc:  rustc week7/ex11_panic_and_recoverable_errors.rs -o /tmp/ex11 && /tmp/ex11
//
// Note on the syllabus wording "panic, except": Rust has no `except` keyword
// and no exceptions. The Rust equivalents shown here are:
//   * panic!()              - abort the current thread of execution, and
//   * Result/Option helpers - unwrap(), expect(), unwrap_or(), match, `?`
//     which are the recoverable-error mechanisms.
// std::panic::catch_unwind is used below so the panic can be *demonstrated*
// without killing the rest of the program (an uncaught panic! would stop
// main() and none of the later examples would ever run).

/// Divides two numbers; panics with a custom message if the divisor is zero.
fn divide(dividend: i32, divisor: i32) -> i32 {
    if divisor == 0 {
        panic!("Cannot divide by zero!");
    }
    dividend / divisor
}

fn main() {
    // --- 1. panic! - demonstrated safely with catch_unwind -----------------
    // Calling divide(10, 0) directly would panic and unwind out of main.
    // catch_unwind traps that panic so we can recover and continue.
    // (The panic message printed to stderr is panic!'s normal output.)
    println!("1. panic! demo (caught with catch_unwind, program continues):");
    let result = std::panic::catch_unwind(|| divide(10, 0));
    match result {
        Ok(value) => println!("Result: {}", value),
        Err(_) => println!("Caught panic: Cannot divide by zero!"),
    }

    // --- 2. Result/Option with unwrap (safe case only) ---------------------
    // checked_div returns an Option: Some(quotient) or None.
    // unwrap() returns the value, and panics if it is None.
    println!("\n2. checked_div + unwrap (safe case):");
    let result = 10_i32.checked_div(5).unwrap();
    println!("Result: {}", result);

    // --- 3. Result/Option with expect (safe case only) ---------------------
    // expect() is like unwrap(), but with a custom panic message.
    println!("\n3. checked_div + expect (safe case):");
    let result = 10_i32.checked_div(2).expect("Cannot divide by zero!");
    println!("Result: {}", result);

    // --- 4. Recoverable handling with match (preferred) --------------------
    println!("\n4. Recoverable handling with match on Option:");
    match 10_i32.checked_div(0) {
        Some(quotient) => println!("Result: {}", quotient),
        None => println!("Recovered from error: cannot divide by zero"),
    }

    // --- 5. Recoverable handling with unwrap_or ----------------------------
    println!("\n5. checked_div + unwrap_or fallback:");
    println!("Result: {}", 10_i32.checked_div(0).unwrap_or(0));

    // The next three lines would each panic if uncommented - that is
    // exactly why they are kept commented out:
    //   let result = divide(10, 0);                                  // panic!
    //   let result = 10_i32.checked_div(0).unwrap();                // panic on None
    //   let result = 10_i32.checked_div(0).expect("no /0 allowed"); // panic on None
}
