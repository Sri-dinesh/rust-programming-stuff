// Week 1 - Experiment 2: Variables, mutability and type references
// Run with Cargo:  cargo run --bin ex02_variables_mutability
// Run with rustc:  rustc week1/ex02_variables_mutability.rs -o /tmp/ex02 && /tmp/ex02

fn main() {
    // Declaring a variable
    let x: i32 = 5; // Immutable variable

    // Printing the value of x
    println!("Value of x: {}", x);

    // Trying to change the value of x will result in a compilation error
    // x = 10; // Uncommenting this line will result in an error because x is immutable

    // Declaring a mutable variable
    let mut y: i32 = 10; // Mutable variable

    // Printing the value of y
    println!("Value of y (before mutation): {}", y);

    // Mutating the value of y
    y = 15;

    // Printing the mutated value of y
    println!("Value of y (after mutation): {}", y);

    // Demonstrating type references.
    // The reference `z` lives only inside this block, so the borrow ends
    // before we make a mutable reference below.
    {
        let z: &i32 = &y; // Creating an immutable reference to y

        // Printing the value of y and its reference
        println!("Value of y: {}", y);
        println!("Reference to y (z): {}", z);

        // Trying to mutate the value through the reference will result in a
        // compilation error
        // *z = 20; // Uncommenting this line will result in an error because
        //             z is an immutable reference
    }

    // Creating a mutable reference to y
    let z_mut: &mut i32 = &mut y;

    // Printing the value of y through its mutable reference
    println!("Mutable reference to y (z_mut): {}", z_mut);

    // Mutating the value of y through the mutable reference
    *z_mut = 20;

    // Printing the mutated value of y (the mutable borrow has ended here)
    println!(
        "Value of y (after mutation through mutable reference): {}",
        y
    );
}
