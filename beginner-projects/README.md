# Three first Rust projects

Three small, self-contained programs built to be **read** as much as run.
Every non-obvious line has a comment explaining *why* it exists, not just what
it does. They get harder in the order they are numbered.

```
calculator/              # 1. basics, functions, match, Result, parsing
guessing_game/           # 2. loops, comparison, rand, Option/Result
temperature_converter/   # 3. enums, impl blocks, validation
```

Each folder is a normal Cargo project, so `cd` into one and:

```bash
cargo run     # build + run
cargo check   # type-check without building a binary
```

---

## 1. Calculator — `calculator/`

```bash
cd calculator
cargo run
# Enter the first number:
# 6
# Enter an operator (+, -, *, /):
# *
# Enter the second number:
# 7
# 6 * 7 = 42
```

**What to notice**

- `fn run() -> Result<(), String>` is the backbone. `Ok(())` means success,
  `Err(String)` means failure with a message.
- `?` after a call means "if this is an error, return it now". This is how
  Rust avoids exceptions: errors are ordinary values that travel up the call
  stack.
- `line.parse::<f64>()` is where text becomes a number. It returns a `Result`
  because the text might not be a number, and `map_err` rewrites the message
  for a human.
- `match` on `line.as_str()` is how we accept only `+ - * /`.
- `'/' if b == 0.0 => ...` is a **match guard**: an arm with an extra
  condition, checked before the general `'/'` arm below it.
- Division by zero is caught explicitly. In floating point, `1.0 / 0.0` is
  `inf`, not a crash — so the program has to decide it is an error.

**Try it yourself**

- Add `%`, `^` (use `f64::powf`), or `sqrt`.
- Make bad input re-prompt instead of exiting (wrap the read in a `loop`).
- Let the user do several calculations in a row.

---

## 2. Guessing Game — `guessing_game/`

```bash
cd guessing_game
cargo run
```

**What to notice**

- `rand::rng().random_range(1..=100)` — `..=` is an inclusive range, so 100
  is possible; `1..100` would stop at 99.
- `loop { ... }` runs until `break`. There is no condition to maintain, which
  is why it fits a game that ends when the player wins.
- `guess.cmp(&secret)` returns `Ordering::{Less, Greater, Equal}`. Matching on
  that is clearer than three `if`s and the compiler checks you handled every
  case.
- Bad input does `continue` instead of quitting: `read_guess` reports the
  problem, `main` decides the game should go on. Notice the split of
  responsibility — the reader validates, the caller decides.
- `parse::<u32>()` uses an unsigned type, so `-5` is rejected for free.
- `attempts` is `mut`; Rust requires `mut` before a variable can be changed.

**Try it yourself**

- Add difficulty levels (1–50, 1–100, 1–1000).
- Add a guess limit and a "you lose" branch.
- Print a hint of how far off the guess was (`difference = guess.abs_diff(secret)`).

---

## 3. Temperature Converter — `temperature_converter/`

```bash
cd temperature_converter
cargo run
# Enter a conversion, for example: 32 F to C
# 32 F to C        -> 32 F = 0.00 C
# 100 C to K       -> 100 C = 373.15 K
# 98.6 F C         -> 98.6 F = 37.00 C   (the "to" is optional)
```

**What to notice**

- `enum Scale { Celsius, Fahrenheit, Kelvin }` — a value is always exactly one
  of these three. `match` on it must cover all three arms, so a scale can
  never be forgotten.
- `impl Scale { ... }` attaches functions to the type. `Scale::parse("F")`
  reads like a method call on the type, and `scale.symbol()` on a value.
- `#[derive(Debug, Clone, Copy, PartialEq)]` is generated code:
  printing with `{:?}`, copying instead of moving, and `==` comparison.
- `match parts.as_slice()` validates the *shape* of the input (how many words,
  and whether the third is "to") before any value parsing happens. Validate
  structure first, then contents.
- `let (value, from, to) = ...` destructures a tuple into three variables.
- Both temperatures funnel through Celsius, so there are 6 formulas instead of
  9, and adding a scale (Rankine, say) only needs two match arms.
- Absolute zero is enforced in `convert`, not in the UI — the rule lives with
  the conversion logic that depends on it.

**Try it yourself**

- Add `Rankine`.
- Accept `32F to C` (no space) by splitting on `to` as well as whitespace.
- Print `body temperature`, `freezing`, `boiling` labels next to results.

---

## A reading order that works

1. Run each program once so you know what normal output looks like.
2. Read `main` first — it is deliberately tiny. Find where it calls `run`.
3. Read `run` top to bottom, and for each `?`, ask: *what error could come
   back here?*
4. Only then read the helpers.
5. Change one thing and run again. Breaking code and reading the compiler's
   message is the fastest way to learn Rust's type system — the compiler
   errors are unusually specific, and they are the actual teacher here.

## Useful commands

```bash
cargo run       # build and run this project
cargo check     # fast type-check, no binary
cargo fmt       # format the code
rm -rf target   # throw away build output to start clean
```
