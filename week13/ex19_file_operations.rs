// Week 13 - Experiment 19: File operations
//   a) Opening a file      b) Reading from a file    c) Writing to a file
//   d) Removing a file     e) Appending to a file
// Run with Cargo:  cargo run --bin ex19_file_operations
// Run with rustc:  rustc week13/ex19_file_operations.rs -o /tmp/ex19 && /tmp/ex19
//
// Order note: writing (c) is done first so that opening (a) cannot fail
// on the very first run when example.txt does not exist yet. Appending (e)
// uses OpenOptions with create(true), so it also works on a fresh file.
// The program is re-runnable: it recreates example.txt every run, and
// removing (d) deletes it at the end.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let file_path = "example.txt";

    // c) Writing to a file (File::create creates or truncates the file)
    let mut write_file = File::create(file_path)?;
    write_file.write_all(b"Hello, world!\n")?;
    drop(write_file); // close the file before opening it for reading
    println!("c) Wrote to {}", file_path);

    // a) Opening a file
    let mut file = File::open(file_path)?;
    println!("a) Opened {}", file_path);

    // b) Reading from a file
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    println!("b) Contents of the file:\n{}", contents);
    drop(file); // close before appending / removing

    // e) Appending to a file (append(true) + create(true): appends, and
    //    creates the file if it does not exist yet)
    let mut append_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file_path)?;
    append_file.write_all(b"Appending content\n")?;
    drop(append_file);
    println!("e) Appended to {}", file_path);

    // Verify the append by reading the file again
    let contents_after = std::fs::read_to_string(file_path)?;
    println!("Contents after appending:\n{}", contents_after);

    // d) Removing a file
    std::fs::remove_file(file_path)?;
    println!("d) Removed {}", file_path);

    Ok(())
}
