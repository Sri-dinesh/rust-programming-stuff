# Rust Programming Lab — B. Tech CSE III Year II Sem (VCE-R22, A8525)

Weeks 1–14, Experiments 1–20. Your supplied programs are kept as close to the
original text as possible; the few places where the given code could not run
as-is are fixed and marked in the file comments (see "Fixes" below).

```
rust-programming-stuff/
├── Cargo.toml          # registers every week file as a [[bin]]
├── src/main.rs         # ROOT menu program (match = Rust's switch-case)
├── run.sh              # root runner script (bash case statement)
├── week1/              # Exp 1-2:   hello world; variables/mutability/references
├── week2/              # Exp 3-4:   type casting; arithmetic operators
├── week3/              # Exp 5-6:   student grades; prime numbers 1..n
├── week4/              # Exp 7-8:   function sum; vector of strings sorted
├── week5/              # Exp 9:     ways of creating iterators
├── week6/              # Exp 10:    string operations (create, slice, ...)
├── week7/              # Exp 11:    panic! / unwrap / expect (recoverable errors)
├── week8/              # Exp 12-13: Result & Option; ownership/data movement
├── week9/              # Exp 14:    ownership in functions
├── week10/             # Exp 15:    building & running with Cargo (demo printout)
├── week11/             # Exp 16-17: trait; pattern matching
├── week12/             # Exp 18:    generic struct & generic functions
├── week13/             # Exp 19:    file operations a-e
└── week14/             # Exp 20:    multithreaded web server (127.0.0.1:8080)
```

> You asked for "till Week 10", but your pasted content runs to Week 14 /
> Experiment 20, so all of it is included. Weeks 11–14 can simply be ignored
> if your submission stops at Week 10.

## How to run

### 1. Root menu program — `src/main.rs` (switch-case via `match`)

```bash
cd rust-programming-stuff   # (skip this if you are already in this folder)
cargo run --bin main                 # interactive menu: type 1-20 or w1-w14, 0 quits
cargo run --bin main -- 5            # experiment 5 only
cargo run --bin main -- ex05         # same
cargo run --bin main -- w3           # all of week 3 (experiments 5 and 6)
cargo run --bin main -- week3        # same
```

After a full `cargo build`, `./target/debug/main 5` also works directly.
If a chosen experiment has not been built yet, the menu falls back to
`cargo run --bin <name>` for it.

### 2. Root shell script — `run.sh` (switch-case via bash `case`)

```bash
./run.sh 5        # experiment 5
./run.sh w3       # week 3      (also: week3, W3, ex05, 05 ...)
./run.sh          # prompt interactively
```

### 3. One experiment directly

```bash
cargo run --bin ex05_student_grades
cargo run --bin ex20_multithreaded_web_server   # server: Ctrl+C to stop
```

### 4. Standalone with `rustc` (as in the lab steps)

Every week file is a complete standalone program with its own `fn main()`:

```bash
rustc week1/ex01_hello_world.rs -o /tmp/ex01 && /tmp/ex01
```

### Experiment 20 (web server)

Terminal 1: `./run.sh 20` (or `cargo run --bin ex20_multithreaded_web_server`)
Terminal 2: `curl http://127.0.0.1:8080/` → `Hello, world!` (HTTP 200);
`curl http://127.0.0.1:8080/unknown` → `404 Not Found`.
Each connection is handled on its own thread. Stop with Ctrl+C.
Standard library only — no `hyper` dependency is needed in `Cargo.toml`.

## Week → experiment → binary map

| Week | Exp | Binary (`cargo run --bin …`) | Topic |
|---|---|---|---|
| 1 | 1 | `ex01_hello_world` | Hello, world! |
| 1 | 2 | `ex02_variables_mutability` | Variables, mutability, references |
| 2 | 3 | `ex03_type_casting` | Type casting with `as` |
| 2 | 4 | `ex04_arithmetic` | Arithmetic operators |
| 3 | 5 | `ex05_student_grades` | Grades: >90 A, >75 B, >65 C (else D) |
| 3 | 6 | `ex06_prime_numbers` | Primes 1..n with for loop |
| 4 | 7 | `ex07_functions_sum` | Function with two parameters |
| 4 | 8 | `ex08_vector_strings` | Vector of strings, sorted |
| 5 | 9 | `ex09_iterators` | Array/range/vector/map/custom iterators |
| 6 | 10 | `ex10_string_operations` | String create/slice/concat/replace… |
| 7 | 11 | `ex11_panic_and_recoverable_errors` | `panic!`, `unwrap`, `expect`, recovery |
| 8 | 12 | `ex12_result_option` | `Result` and `Option` enums |
| 8 | 13 | `ex13_ownership_movement` | Move / clone / borrow rules |
| 9 | 14 | `ex14_ownership_in_functions` | Ownership passed to / returned from fns |
| 10 | 15 | `ex15_cargo_demo` | Cargo build/run/test/release/clean steps |
| 11 | 16 | `ex16_trait` | Define, implement, use a trait |
| 11 | 17 | `ex17_pattern_matching` | `match` on enums |
| 12 | 18 | `ex18_generics` | Generic struct `Pair<T>` + generic fn |
| 13 | 19 | `ex19_file_operations` | Open/read/write/append/remove a file |
| 14 | 20 | `ex20_multithreaded_web_server` | Thread-per-connection HTTP server |

## Fixes applied to the supplied code (behaviour preserved)

- **Exp 2:** the immutable reference is scoped in its own block so the later
  mutable reference is accepted (otherwise the borrow checker rejects the
  `&mut y` while `z` is still alive).
- **Exp 9:** ranges have no `.iter()` method — `(1..=5).into_iter()` is used.
  The custom `Counter` iterator is defined at top level instead of inside
  `main`, and a `filter` example was added as a bonus adapter.
- **Exp 10:** `contains`/`replace` now use `"college"`, a substring that
  actually occurs in the string (the supplied text searched for `"world"`).
- **Exp 11:** Rust has no `except` keyword, and an uncaught `panic!` would
  kill the program before the `unwrap`/`expect` demos. The panic is now
  caught with `std::panic::catch_unwind`, the safe `unwrap`/`expect` cases
  run, and the would-panic lines are kept commented.
- **Exp 12:** creates a sample `example.txt` if missing, so the `Ok` branch
  is exercised on any machine; `None` is handled with `unwrap_or`/`match`.
- **Exp 19:** writing is done first, and appending uses
  `OpenOptions::create(true).append(true)`, so opening either file can no
  longer fail on the first run (the supplied order errored when
  `example.txt` / `append_example.txt` did not exist). Re-runnable.
- **Exp 20:** read/write errors per-connection no longer panic a thread;
  unknown paths return 404. No external crates.

## Notes

- Experiments 12 and 19 use `example.txt` in the current directory
  (Exp 19 removes it again at the end; Exp 12 recreates it if absent).
- Build output goes to `target/` (ignored). `cargo clean` removes it.
- `cargo fmt` has been run; all 20 experiments compile with both
  `cargo build` and standalone `rustc`, and Exp 1–19 exit with code 0.
