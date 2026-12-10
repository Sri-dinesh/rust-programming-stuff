// Week 6 - Experiment 10: String operations - creation, slicing, etc.
// Run with Cargo:  cargo run --bin ex10_string_operations
// Run with rustc:  rustc week6/ex10_string_operations.rs -o /tmp/ex10 && /tmp/ex10

fn main() {
    // Creation of a string
    let mut s = String::from("vardhaman");

    // Appending to a string (push_str for &str, push for one char)
    s.push_str(", college");
    s.push('!');
    println!("Appended String: {}", s);

    // Concatenation of strings.
    // `s1 + &s2` moves s1 into the result, so s1 cannot be used afterwards.
    let s1 = String::from("vardhaman, ");
    let s2 = String::from("college!");
    let s3 = s1 + &s2;
    println!("Concatenated String: {}", s3);

    // Slicing a string (byte indices; valid here because the text is ASCII)
    let word = "vardhaman college";
    let sliced = &word[0..5];
    println!("Sliced String: {}", sliced);

    // Iterating over characters in a string
    println!("Characters in '{}':", s3);
    for c in s3.chars() {
        println!("{}", c);
    }

    // String length (number of bytes)
    println!("Length of '{}' is {}", s3, s3.len());

    // Check if a string contains a substring
    let check_substring = "college";
    println!(
        "Does '{}' contain '{}': {}",
        s3,
        check_substring,
        s3.contains(check_substring)
    );

    // Replace a substring.
    // ("college" really occurs in s3, so the replacement is visible.)
    let replaced_string = s3.replace("college", "Rust");
    println!("Replaced String: {}", replaced_string);
}
