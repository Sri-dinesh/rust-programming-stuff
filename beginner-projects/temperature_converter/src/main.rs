//! Project 3 — Temperature Converter
//!
//! Converts between Celsius, Fahrenheit and Kelvin. Run it with:
//!
//!     cargo run
//!
//! then type input in the form `32 F to C`.
//!
//! Concepts: enums, `impl` blocks, `match`, functions, and input validation.

use std::io;

/// The three scales we support.
///
/// An enum is the right tool because a scale is one of a fixed set of values —
/// never anything else. Once you have a `Scale`, the compiler knows there are
/// only three cases to handle, so a `match` over it can never miss one.
///
/// `Copy` means the value can be passed around freely without moving it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Scale {
    Celsius,
    Fahrenheit,
    Kelvin,
}

impl Scale {
    /// Turns user text such as `"F"` or `"fahrenheit"` into a `Scale`.
    ///
    /// `to_ascii_lowercase()` makes the lookup case-insensitive, so `c`, `C`
    /// and `Celsius` all work.
    fn parse(text: &str) -> Result<Scale, String> {
        match text.to_ascii_lowercase().as_str() {
            "c" | "celsius" => Ok(Scale::Celsius),
            "f" | "fahrenheit" => Ok(Scale::Fahrenheit),
            "k" | "kelvin" => Ok(Scale::Kelvin),
            _ => Err(format!(
                "\"{text}\" is not a temperature scale (use C, F, or K)"
            )),
        }
    }

    /// The short label used when printing a result.
    ///
    /// `self` (not `&self`) works because `Scale` is `Copy`: the value is
    /// small enough to copy rather than borrow.
    fn symbol(self) -> &'static str {
        match self {
            Scale::Celsius => "C",
            Scale::Fahrenheit => "F",
            Scale::Kelvin => "K",
        }
    }
}

fn main() {
    // Same shape as the other projects: `main` only reports errors, `run`
    // does the work.
    if let Err(message) = run() {
        eprintln!("Error: {message}");
    }
}

fn run() -> Result<(), String> {
    println!("Enter a conversion, for example: 32 F to C");
    let input = read_line()?;

    // Destructuring: `parse_input` returns a tuple of three values, and this
    // pulls it apart into three named variables in one step.
    let (value, from, to) = parse_input(&input)?;
    let result = convert(value, from, to)?;

    // `{:.2}` prints exactly two decimal places, which hides float noise like
    // 32.00000000000001 and keeps the output tidy.
    println!("{value} {} = {result:.2} {}", from.symbol(), to.symbol());
    Ok(())
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|error| format!("could not read input: {error}"))?;
    Ok(line.trim().to_string())
}

/// Splits `"32 F to C"` into its three useful parts: the number and the two
/// scales. The literal word `to` is optional, so `"32 F C"` also works.
///
/// Matching on `parts.as_slice()` lets us check the *shape* of the input
/// (how many words, and whether the third one is "to") before parsing it.
/// This is a common Rust pattern: validate the structure first, then the
/// individual values.
fn parse_input(input: &str) -> Result<(f64, Scale, Scale), String> {
    let parts: Vec<&str> = input.split_whitespace().collect();

    let (value_text, from_text, to_text) = match parts.as_slice() {
        [value, from, word, to] if word.eq_ignore_ascii_case("to") => (*value, *from, *to),
        [value, from, to] => (*value, *from, *to),
        _ => return Err("expected input like \"32 F to C\"".to_string()),
    };

    let value = value_text
        .parse::<f64>()
        .map_err(|_| format!("\"{value_text}\" is not a number"))?;

    Ok((value, Scale::parse(from_text)?, Scale::parse(to_text)?))
}

/// Converts a value between any two scales.
///
/// The cleanest approach is to funnel everything through Celsius: convert the
/// input to Celsius, then convert Celsius to the target. That way there are
/// only six formulas to write instead of nine, and adding a scale later only
/// needs two new match arms.
fn convert(value: f64, from: Scale, to: Scale) -> Result<f64, String> {
    let celsius = to_celsius(value, from);

    // Absolute zero is -273.15 °C. Anything below that is not a real
    // temperature, so we reject it instead of returning a nonsense number.
    if celsius < -273.15 {
        return Err(format!("{value} {} is below absolute zero", from.symbol()));
    }

    Ok(from_celsius(celsius, to))
}

fn to_celsius(value: f64, scale: Scale) -> f64 {
    match scale {
        Scale::Celsius => value,
        Scale::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        Scale::Kelvin => value - 273.15,
    }
}

fn from_celsius(celsius: f64, scale: Scale) -> f64 {
    match scale {
        Scale::Celsius => celsius,
        Scale::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        Scale::Kelvin => celsius + 273.15,
    }
}
