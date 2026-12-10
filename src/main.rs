// Root menu program for the Rust lab (Weeks 1-14 / Experiments 1-20).
//
// Rust has no `switch`/`case` keyword - `match` is the switch-case,
// and it is used below to dispatch on the user's choice.
//
// Usage (from the rust-programming-stuff/ folder):
//   cargo run --bin main                 Interactive menu: type a number, press Enter
//   cargo run --bin main -- 5            Run experiment 5 (grades)
//   cargo run --bin main -- ex05         Same thing
//   cargo run --bin main -- w3           Run ALL of week 3 (experiments 5 and 6)
//   cargo run --bin main -- week3        Same thing
//   cargo build && ./target/debug/main 1 (after a full build, runs the built binary)
//
// Choices:
//   1..20        -> run that experiment
//   w1..w14      -> run every experiment in that week, in order
//   ex1..ex20    -> same as the plain number
//   help / list  -> show the menu again
//   0 / q / quit -> exit (interactive mode)
//
// Note: experiment 20 (web server) runs until you press Ctrl+C.

use std::env;
use std::io::{self, BufRead, Write};
use std::process::Command;

/// What the user asked for, parsed from their input.
enum Choice {
    Exit,
    Help,
    Experiment(u32),
    Week(u32),
    Invalid(String),
}

/// Switch-case (match) #1: experiment number -> binary name in target/debug/.
fn bin_for_experiment(n: u32) -> Option<&'static str> {
    match n {
        1 => Some("ex01_hello_world"),
        2 => Some("ex02_variables_mutability"),
        3 => Some("ex03_type_casting"),
        4 => Some("ex04_arithmetic"),
        5 => Some("ex05_student_grades"),
        6 => Some("ex06_prime_numbers"),
        7 => Some("ex07_functions_sum"),
        8 => Some("ex08_vector_strings"),
        9 => Some("ex09_iterators"),
        10 => Some("ex10_string_operations"),
        11 => Some("ex11_panic_and_recoverable_errors"),
        12 => Some("ex12_result_option"),
        13 => Some("ex13_ownership_movement"),
        14 => Some("ex14_ownership_in_functions"),
        15 => Some("ex15_cargo_demo"),
        16 => Some("ex16_trait"),
        17 => Some("ex17_pattern_matching"),
        18 => Some("ex18_generics"),
        19 => Some("ex19_file_operations"),
        20 => Some("ex20_multithreaded_web_server"),
        _ => None,
    }
}

/// Switch-case (match) #2: week number -> the experiments in that week.
fn experiments_for_week(week: u32) -> &'static [&'static str] {
    match week {
        1 => &["ex01_hello_world", "ex02_variables_mutability"],
        2 => &["ex03_type_casting", "ex04_arithmetic"],
        3 => &["ex05_student_grades", "ex06_prime_numbers"],
        4 => &["ex07_functions_sum", "ex08_vector_strings"],
        5 => &["ex09_iterators"],
        6 => &["ex10_string_operations"],
        7 => &["ex11_panic_and_recoverable_errors"],
        8 => &["ex12_result_option", "ex13_ownership_movement"],
        9 => &["ex14_ownership_in_functions"],
        10 => &["ex15_cargo_demo"],
        11 => &["ex16_trait", "ex17_pattern_matching"],
        12 => &["ex18_generics"],
        13 => &["ex19_file_operations"],
        14 => &["ex20_multithreaded_web_server"],
        _ => &[],
    }
}

fn print_menu() {
    println!("==================== Rust Lab Menu ====================");
    println!("Enter an experiment number 1-20, or a week like w1/w3/week12.");
    println!("--------------------------------------------------------");
    println!("Week  1:  1  Hello world            |  2  Variables & mutability");
    println!("Week  2:  3  Type casting           |  4  Arithmetic operators");
    println!("Week  3:  5  Student grades         |  6  Prime numbers");
    println!("Week  4:  7  Function sum           |  8  Vector of strings");
    println!("Week  5:  9  Iterators");
    println!("Week  6: 10  String operations");
    println!("Week  7: 11  panic! / recoverable errors");
    println!("Week  8: 12  Result & Option enums  | 13  Ownership & movement");
    println!("Week  9: 14  Ownership in functions");
    println!("Week 10: 15  Cargo build & run demo");
    println!("Week 11: 16  Traits                 | 17  Pattern matching");
    println!("Week 12: 18  Generic struct & functions");
    println!("Week 13: 19  File operations");
    println!("Week 14: 20  Multithreaded web server (runs until Ctrl+C)");
    println!("--------------------------------------------------------");
    println!("0 / q = quit,  help = show this menu again");
    println!("========================================================");
}

/// Runs one experiment binary and returns its exit code.
/// Prefers the already-built binary next to this menu binary
/// (target/debug/<name>); if it is not built yet, falls back to
/// `cargo run --bin <name>`.
fn run_bin(bin: &str) -> i32 {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let path = dir.join(bin);
            if path.exists() {
                return match Command::new(&path).status() {
                    Ok(status) => status.code().unwrap_or(1),
                    Err(e) => {
                        eprintln!("Failed to run {}: {}", path.display(), e);
                        1
                    }
                };
            }
        }
    }

    eprintln!("({} not built yet - running via cargo...)", bin);
    match Command::new("cargo")
        .args(["run", "--quiet", "--bin", bin])
        .status()
    {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => {
            eprintln!(
                "Failed to run '{}': {}. Run `cargo build` in this project folder first.",
                bin, e
            );
            1
        }
    }
}

/// Parses raw user input ("5", "ex05", "w3", "week3", "quit", ...) into a Choice.
fn parse_choice(raw: &str) -> Choice {
    let s = raw
        .trim()
        .to_ascii_lowercase()
        .replace(' ', "")
        .replace('-', "");

    // Switch-case (match) on the literal commands first.
    match s.as_str() {
        "0" | "q" | "quit" | "exit" => return Choice::Exit,
        "h" | "help" | "menu" | "list" => return Choice::Help,
        _ => {}
    }

    // Week forms: week3 / wk3 / w3
    for prefix in ["week", "wk", "w"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            if let Ok(week) = rest.parse::<u32>() {
                return Choice::Week(week);
            }
        }
    }

    // Experiment forms: ex5 / ex05, or a bare number like 5
    let digits = s.strip_prefix("ex").unwrap_or(&s);
    if let Ok(n) = digits.parse::<u32>() {
        return Choice::Experiment(n);
    }

    Choice::Invalid(s)
}

/// Switch-case (match) #3: dispatch on the parsed choice.
/// Returns (should_exit, exit_code).
fn run_choice(choice: Choice) -> (bool, i32) {
    match choice {
        Choice::Exit => {
            println!("Bye!");
            (true, 0)
        }
        Choice::Help => {
            print_menu();
            (false, 0)
        }
        Choice::Experiment(n) => match bin_for_experiment(n) {
            Some(bin) => {
                println!("\n--- Experiment {}: {} ---", n, bin);
                (false, run_bin(bin))
            }
            None => {
                eprintln!("Unknown experiment '{}'. Enter a number from 1 to 20.", n);
                (false, 2)
            }
        },
        Choice::Week(week) => {
            let bins = experiments_for_week(week);
            if bins.is_empty() {
                eprintln!("Unknown week '{}'. Enter a week from w1 to w14.", week);
                return (false, 2);
            }
            let mut code = 0;
            for bin in bins {
                println!("\n--- Week {}: {} ---", week, bin);
                code = run_bin(bin);
                if code != 0 {
                    break; // stop the week if one experiment failed
                }
            }
            (false, code)
        }
        Choice::Invalid(text) => {
            eprintln!(
                "I don't understand '{}'. Enter 1-20, w1-w14, help, or 0 to quit.",
                text
            );
            (false, 2)
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    // Single-run mode: cargo run --bin main -- 5   (or: -- w3)
    if !args.is_empty() {
        let selector = args.join(" ");
        let (exit, code) = run_choice(parse_choice(&selector));
        let _ = exit; // in single-run mode we exit either way
        std::process::exit(code);
    }

    // Interactive mode: show the menu, then keep asking until 0/q/EOF.
    print_menu();
    let stdin = io::stdin();
    let mut lines = stdin.lock();

    loop {
        print!("\nEnter experiment (1-20), week (w1-w14), help, or 0 to quit: ");
        let _ = io::stdout().flush();

        let mut input = String::new();
        match lines.read_line(&mut input) {
            Ok(0) => break, // EOF (Ctrl+D) - exit cleanly
            Ok(_) => {
                let (should_exit, _code) = run_choice(parse_choice(&input));
                if should_exit {
                    break;
                }
            }
            Err(e) => {
                eprintln!("Failed to read input: {}", e);
                break;
            }
        }
    }
}
