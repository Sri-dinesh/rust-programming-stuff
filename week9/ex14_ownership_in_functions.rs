// Week 9 - Experiment 14: Ownership in functions
// Run with Cargo:  cargo run --bin ex14_ownership_in_functions
// Run with rustc:  rustc week9/ex14_ownership_in_functions.rs -o /tmp/ex14 && /tmp/ex14

/// Takes ownership of a String. When the function ends, `s` goes out of
/// scope and its memory is freed.
fn take_ownership(s: String) {
    println!("Inside take_ownership function: {}", s);
}

/// Borrows a String. `s` is only a reference, so the memory it refers to
/// is NOT freed when the function ends.
fn borrow_string(s: &String) {
    println!("Inside borrow_string function: {}", s);
}

/// Creates a String and returns it - ownership transfers to the caller.
fn return_string() -> String {
    let s = String::from("returned string");
    s // Ownership is transferred to the caller when s is returned
}

fn main() {
    // Creating a String
    let s1 = String::from("hello");

    // Passing ownership to a function
    take_ownership(s1);
    // println!("After take_ownership: {}", s1);
    // ^ Compile error: ownership was transferred to the function.

    // Borrowing a String
    let s2 = String::from("world");
    borrow_string(&s2); // Passing a reference to the String
    println!("After borrow_string: {}", s2); // Valid: s2 was only borrowed

    // Function returning a String
    let returned_string = return_string();
    println!("Returned string: {}", returned_string);
}
