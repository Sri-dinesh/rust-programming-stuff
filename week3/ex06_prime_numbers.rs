// Week 3 - Experiment 6: Print all prime numbers from 1 to n using a for loop
// Run with Cargo:  cargo run --bin ex06_prime_numbers
// Run with rustc:  rustc week3/ex06_prime_numbers.rs -o /tmp/ex06 && /tmp/ex06

fn is_prime(num: u32) -> bool {
    if num <= 1 {
        return false;
    }
    for i in 2..=(num / 2) {
        if num % i == 0 {
            return false;
        }
    }
    true
}

fn print_primes_up_to_n(n: u32) {
    println!("Prime numbers from 1 to {}:", n);
    for num in 2..=n {
        if is_prime(num) {
            println!("{}", num);
        }
    }
}

fn main() {
    let n = 15; // Change this value to set the upper limit
    print_primes_up_to_n(n);
}
