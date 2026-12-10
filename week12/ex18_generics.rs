// Week 12 - Experiment 18: Generic struct and generic functions
// Run with Cargo:  cargo run --bin ex18_generics
// Run with rustc:  rustc week12/ex18_generics.rs -o /tmp/ex18 && /tmp/ex18

/// A generic struct holding two values of the same type `T`.
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    /// Constructor method to create a new Pair.
    fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }

    /// Method to get the first element of the Pair.
    fn get_first(&self) -> &T {
        &self.first
    }

    /// Method to get the second element of the Pair.
    fn get_second(&self) -> &T {
        &self.second
    }
}

/// A generic function: swaps the elements of any Pair<T>.
fn swap_pair_elements<T>(pair: &mut Pair<T>) {
    std::mem::swap(&mut pair.first, &mut pair.second);
}

fn main() {
    // Create a Pair of integers
    let mut pair_of_ints = Pair::new(5, 10);
    println!(
        "Original Pair: ({}, {})",
        pair_of_ints.get_first(),
        pair_of_ints.get_second()
    );

    // Swap elements of the Pair
    swap_pair_elements(&mut pair_of_ints);
    println!(
        "Pair after swapping: ({}, {})",
        pair_of_ints.get_first(),
        pair_of_ints.get_second()
    );

    // Create a Pair of strings - same generic code, different T
    let mut pair_of_strings = Pair::new("hello", "world");
    println!(
        "Original Pair: ({}, {})",
        pair_of_strings.get_first(),
        pair_of_strings.get_second()
    );

    // Swap elements of the Pair
    swap_pair_elements(&mut pair_of_strings);
    println!(
        "Pair after swapping: ({}, {})",
        pair_of_strings.get_first(),
        pair_of_strings.get_second()
    );
}
