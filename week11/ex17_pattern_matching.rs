// Week 11 - Experiment 17: Pattern matching with `match`
// Run with Cargo:  cargo run --bin ex17_pattern_matching
// Run with rustc:  rustc week11/ex17_pattern_matching.rs -o /tmp/ex17 && /tmp/ex17

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    // Add more states if needed
}

/// `match` must cover every variant of Coin, and it can destructure
/// the nested UsState inside Quarter(state).
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        }
    }
}

fn main() {
    let penny = Coin::Penny;
    let nickel = Coin::Nickel;
    let dime = Coin::Dime;
    let alabama_quarter = Coin::Quarter(UsState::Alabama);
    let alaska_quarter = Coin::Quarter(UsState::Alaska);

    println!("Value of a penny: {} cents", value_in_cents(penny));
    println!("Value of a nickel: {} cents", value_in_cents(nickel));
    println!("Value of a dime: {} cents", value_in_cents(dime));
    println!(
        "Value of an Alabama quarter: {} cents",
        value_in_cents(alabama_quarter)
    );
    println!(
        "Value of an Alaska quarter: {} cents",
        value_in_cents(alaska_quarter)
    );
}
