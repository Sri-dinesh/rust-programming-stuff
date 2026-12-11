# Installing Rust on Ubuntu

A simple, step-by-step guide to installing Rust on Ubuntu using the
official installer, **rustup**. Total time: about 5–10 minutes.

After following this guide you will have:

| Tool | What it is |
|---|---|
| `rustc` | The Rust compiler |
| `cargo` | Rust's build tool and package manager (creates projects, builds and runs programs) |
| `rustup` | The tool that installs and updates Rust itself |

Unlike Windows, Ubuntu needs no large extra toolchain — just two small
prerequisite packages in Step 1.

## Step 1 — Install the prerequisite packages

Open a terminal with **Ctrl + Alt + T**, then run:

```bash
sudo apt update
sudo apt install -y curl build-essential
```

- `sudo` will ask for your password (typing it shows nothing on screen —
  that is normal). Press Enter to continue.
- `curl` downloads the Rust installer in Step 2.
- `build-essential` provides the linker (`cc`/`gcc`) and C library files
  that Rust needs to turn your code into an executable. Without it,
  compiling fails with a "linker `cc` not found" error.

## Step 2 — Install Rust

Run the official rustup installer:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The installer shows a menu of options. Simply press **Enter** to accept
the default installation (stable toolchain, recommended settings).

Wait a few minutes while it downloads. When it finishes it prints
*"Rust is installed now. Great!"*.

> Rust installs per-user into `~/.cargo/bin` and `~/.rustup` — no
> administrator rights are needed for Rust itself, and it does not
> interfere with any Rust packages from `apt` (which you should not
> install — always use rustup, so you can update with `rustup update`).

## Step 3 — Reload the terminal and verify

Make the new tools available in your current terminal:

```bash
source "$HOME/.cargo/env"
```

Then check the installation:

```bash
rustc --version
cargo --version
rustup --version
```

You should see output in this format (your version numbers and dates
will differ — that is expected):

```
rustc 1.xx.x (0000000 2025-01-01)
cargo 1.xx.x (0000000 2025-01-01)
rustup 1.xx.x (0000000 2025-01-01)
```

If all three print a version, Rust is installed correctly. ✅

(Alternatively, close and reopen the terminal instead of running the
`source` command — either way, *new* terminals pick Rust up
automatically from now on.)

## Step 4 — Run your first program

The normal way is with Cargo, which creates a project, compiles it, and
runs it:

```bash
cargo new hello_rust
cd hello_rust
cargo run
```

Output:

```
Hello, world!
```

(`cargo new` creates `src/main.rs` with a "Hello, world!" program
already in it, so it runs as-is. The first `cargo run` takes a few
seconds to compile — later runs are fast.)

For a quick single file without Cargo, create `hello.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

then compile and run it:

```bash
rustc hello.rs
./hello
```

Note: on Linux the output program has no `.exe` extension — it is
simply named `hello`.

## Step 5 — Running this repository's programs

Open a terminal in this repository's folder on Ubuntu. The `run.sh`
script works directly here:

```bash
./run.sh 2    # runs every program in week2/
```

Or run one program directly with Cargo:

```bash
cargo run --bin ex03_type_casting
```

Week 14 (`ex20_multithreaded_web_server`) starts a web server that runs
until you stop it with **Ctrl+C**; test it from another terminal with
`curl http://127.0.0.1:8080/`.

## Optional — VS Code editor

You can write Rust in any editor, but **VS Code** with the official
**rust-analyzer** extension (search for it in the Extensions panel,
Ctrl+Shift+P → "Extensions: Install Extensions") gives error
highlighting and suggestions. Install VS Code from
<https://code.visualstudio.com/> or the Ubuntu Software app, then open
your project folder in it — it uses the `rustc`/`cargo` installed above.

## Updating and uninstalling

```bash
rustup update            # update to the latest stable Rust
rustup self uninstall    # remove Rust completely
```

## Troubleshooting

| Symptom | Fix |
|---|---|
| `rustc: command not found` (same for `cargo`) | Run `source "$HOME/.cargo/env"` as in Step 3, or close and reopen the terminal. |
| `error: linker 'cc' not found` when compiling | The prerequisite package is missing: `sudo apt install -y build-essential`, then compile again. |
| `curl: command not found` | `sudo apt install -y curl`, then repeat Step 2. |
| Installer stopped midway (e.g. internet dropped) | Just run the Step 2 command again — rustup will pick up where it left off. |
| `sudo apt` says the packages are already the newest version | Fine — they are installed; continue to Step 2. |

## Official links

- Install Rust (source of the Step 2 command): <https://www.rust-lang.org/tools/install>
- rustup book (installation and toolchain management): <https://rust-lang.github.io/rustup/>
- Rust getting started / the online book: <https://www.rust-lang.org/learn/get-started>
- VS Code: <https://code.visualstudio.com/>
