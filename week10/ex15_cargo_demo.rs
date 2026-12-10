// Week 10 - Experiment 15: Building and Running a Project with Cargo
// Run with Cargo:  cargo run --bin ex15_cargo_demo
// Run with rustc:  rustc week10/ex15_cargo_demo.rs -o /tmp/ex15 && /tmp/ex15
//
// Cargo is Rust's package manager and build system. This very folder
// (rust-programming-stuff/) is a Cargo project demonstrating every step below:
//
//   1. Create the project:
//        cargo new my_project_name
//      (This lab was created the same way, then the weekN/ files were
//       registered as [[bin]] targets in Cargo.toml.)
//
//   2. Go into the project directory:
//        cd my_project_name
//
//   3. Edit src/main.rs (here: src/main.rs is the root menu program,
//      and each weekN/*.rs file is one experiment program).
//
//   4. Build the project:
//        cargo build
//      -> binaries appear in target/debug/
//
//   5. Run the project:
//        cargo run                      (default binary)
//        cargo run --bin ex01_hello_world   (one experiment)
//        cargo run --bin main -- 5          (root menu, experiment 5)
//
//   6. Run tests (if any):
//        cargo test
//
//   7. Release build (optimised):
//        cargo build --release          -> target/release/
//
//   8. Clean build artifacts:
//        cargo clean                    -> deletes target/
//
//   9. Check without building:
//        cargo check
//
// This program simply prints those steps so the experiment can be run
// like all the others; the commands above are the actual demonstration.

fn main() {
    println!("Building and Running a Project with Cargo");
    println!("==========================================");
    println!("1. Create a project:   cargo new my_project_name");
    println!("2. Enter the folder:   cd my_project_name");
    println!("3. Edit the code:      src/main.rs  (here: src/main.rs + weekN/*.rs)");
    println!("4. Build:              cargo build        -> target/debug/");
    println!("5. Run:                cargo run");
    println!("                       cargo run --bin ex01_hello_world");
    println!("                       cargo run --bin main -- 5");
    println!("6. Test:               cargo test");
    println!("7. Release build:      cargo build --release");
    println!("8. Clean:              cargo clean");
    println!("9. Type-check only:    cargo check");
    println!();
    println!("This lab (rust-programming-stuff/) is itself such a Cargo project:");
    println!("its Cargo.toml registers every weekN/*.rs file as a [[bin]].");
}
