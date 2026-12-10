# Installing Rust on Windows 10 / 11

A step-by-step guide to installing Rust on a Windows 10 or Windows 11 PC
using the official installer, **rustup**.

After following this guide you will have:

| Tool | What it is |
|---|---|
| `rustc` | The Rust compiler |
| `cargo` | Rust's build tool and package manager (creates projects, builds and runs programs) |
| `rustup` | The tool that installs and updates Rust itself |

This guide uses the **native Windows (MSVC)** toolchain, which is the
recommended default on Windows. It compiles to ordinary Windows `.exe`
programs. An alternative using WSL (Linux on Windows) is briefly described
in Appendix B at the end of this guide.

## Before you begin

- Windows 10 or Windows 11 (64-bit is typical; see the note on architectures
  in Step 2)
- An internet connection — the installers download several hundred MB
- Several GB of free disk space — Microsoft's C++ Build Tools (Step 1) are
  the largest part. The full Visual Studio IDE is **not** required.
- Installing the C++ Build Tools may prompt for administrator permission
  (a Windows UAC prompt). That is normal. Rust itself installs per-user,
  into `%USERPROFILE%\.cargo` and `%USERPROFILE%\.rustup`, with no admin
  rights needed.

## Step 1 — Install the Microsoft C++ Build Tools (required prerequisite)

Rust turns your code into an `.exe` using a **linker**. On Windows that
linker comes from Microsoft's C++ build tools, so they must be installed
before (or right after) Rust. If this step is skipped, compiling later
fails with errors such as:

```
error: linker `link.exe` not found
```

### Installation

1. Download **Build Tools for Visual Studio** from Microsoft:
   <https://visualstudio.microsoft.com/visual-cpp-build-tools/>
2. Run the downloaded installer (`vs_buildtools.exe`). Accept the UAC
   administrator prompt if it appears.
3. On the **Workloads** tab, tick **Desktop development with C++**, then
   click **Install** (bottom right).

   This one tick-box installs everything Rust needs: the MSVC C++ tools
   (the linker and libraries) and a Windows 10/11 SDK (the Windows API
   import libraries).

   On the **Language packs** tab, adding the **English** pack is
   recommended, so error messages appear in English.
4. Wait for the installation to finish. Restart the PC if the installer
   asks you to.

> **Already have Visual Studio?** If you already have Visual Studio (2022
> or later) with the "Desktop development with C++" workload installed,
> you can skip this step entirely.
>
> **Minimal install instead of the workload:** on the **Individual
> components** tab you can select just:
> - MSVC v143 – VS 2022 C++ x64/x86 build tools (Latest) — or the latest
>   equivalent in your version of the installer
> - Windows 11 SDK (a recent version, e.g. 10.0.22621.0)
>
> Note that `rustup-init.exe` (Step 2) also *offers* to install these
> prerequisites for you automatically if it finds them missing — but it
> installs the full Visual Studio Community edition by default, which is
> much larger than these Build Tools. Installing the Build Tools yourself
> first, as above, is the lighter option.

## Step 2 — Install Rust with rustup-init.exe

1. Go to the official Rust install page and download the Windows installer:
   <https://www.rust-lang.org/tools/install>
   (the direct download link is <https://win.rustup.rs/>)

   Most Windows 10/11 PCs are **x64** — download the x64 build
   (`rustup-init.exe` for x86_64). If your device is a Windows-on-ARM
   machine (e.g. some newer Surface devices), download the ARM64 build
   instead.

2. Double-click `rustup-init.exe` and run it.

   - If a UAC prompt appears, allow it.
   - If Windows SmartScreen shows a blue warning, first confirm the file
     really came from the official link above, then click
     **More info → Run anyway**.

3. A console window opens showing the current installation options
   (default host `x86_64-pc-windows-msvc`, default toolchain `stable`,
   profile `default`, modify `PATH`: yes) and a menu:

   ```
   1) Proceed with installation (default)
   2) Customize installation
   3) Cancel installation
   ```

   Press **Enter** (or type `1` and press Enter) to proceed with the
   default installation. Only choose option 2 if you want to change the
   toolchain, components, or install location — not needed for normal use.

4. Wait while rustup downloads and installs the stable toolchain. This
   takes a few minutes depending on your connection. When it finishes it
   prints a message like *"Rust is installed now. Great!"* — close the
   window.

   Rust is installed under `%USERPROFILE%\.cargo\bin` (the `rustc`,
   `cargo`, and `rustup` programs live there), and rustup has added that
   folder to your `PATH` environment variable.

## Step 3 — Open a new terminal and verify the installation

> **Important:** PATH changes only take effect in *new* terminals. Close
> any PowerShell / Command Prompt / Windows Terminal windows you had open
> before installing, and open a **fresh** one now
> (Start menu → search "PowerShell", or "Windows Terminal", or "cmd").

Run:

```powershell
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

Optionally, `rustup show` displays more detail. The important lines are:

```
Default host: x86_64-pc-windows-msvc
...
stable-x86_64-pc-windows-msvc (default)
```

If all three `--version` commands print a version, Rust is installed
correctly. ✅

## Step 4 — Write and run your first program

There are two ways. Both are shown because you will use both: quick
single-file programs with `rustc`, and real projects with `cargo`.

### 4a. Quick single-file program with rustc

1. Create a folder, e.g. `hello_rust`, and inside it create a file named
   `hello.rs` (in Notepad or any editor — make sure the name is exactly
   `hello.rs`, not `hello.rs.txt`) containing:

   ```rust
   fn main() {
       println!("Hello, world!");
   }
   ```

2. In PowerShell, go into that folder and compile and run it:

   ```powershell
   cd hello_rust
   rustc hello.rs
   .\hello.exe
   ```

   Output:

   ```
   Hello, world!
   ```

   Notes:
   - `rustc hello.rs` produces `hello.exe` in the same folder.
   - In PowerShell you must type `.\hello.exe` (with the `.\`) — PowerShell
     does not run programs from the current folder by bare name. (In
     Command Prompt, `hello.exe` also works.)

### 4b. A Cargo project (the normal way)

Cargo projects are how every program in this repository is organised.

```powershell
cargo new hello_rust_project
cd hello_rust_project
cargo run
```

`cargo new` creates a project folder with a `Cargo.toml` file and
`src\main.rs` already containing a "Hello, world!" program, so
`cargo run` compiles it and prints:

```
Hello, world!
```

Useful Cargo commands to know:

| Command | What it does |
|---|---|
| `cargo run` | Compile the project and run it |
| `cargo build` | Compile only; the program lands in `target\debug\<name>.exe` |
| `cargo run --release` | Compile with optimizations, then run (release build in `target\release\`) |
| `cargo clean` | Delete the `target\` build folder |

The first `cargo run` in a new project takes a few seconds while it
compiles — that is normal, and later runs are fast.

## Step 5 (optional, recommended) — VS Code editor

You can write Rust in any text editor, but VS Code with the official
Rust extension makes editing much easier (error highlighting, goto
definition, suggestions).

1. Install VS Code from <https://code.visualstudio.com/>.
2. Open VS Code → Extensions panel (Ctrl+Shift+X) → search for
   **rust-analyzer** (by the Rust Project) → Install.
3. Open your project folder with **File → Open Folder…**. The extension
   uses the `rustc`/`cargo` installed above — no extra Rust download.

   If you open VS Code's integrated terminal and `rustc` is "not
   recognized" there, fully restart VS Code: terminals opened before the
   Rust install still carry the old PATH.

## Step 6 — Running this repository's programs on Windows

Open PowerShell (or Windows Terminal) in this repository's folder. Each
week's programs are Cargo binaries, for example:

```powershell
cargo run --bin ex03_type_casting
cargo run --bin ex04_arithmetic
```

To run **every** program in a week folder at once (the PowerShell
equivalent of `./run.sh <week>`), use:

```powershell
# Change 2 to the week you want (for example 3 for week3)
$week = 2
Get-ChildItem "week$week\*.rs" | Sort-Object Name | ForEach-Object {
    $bin = $_.BaseName
    Write-Host "=== week$week/$($_.Name) ($bin) ==="
    cargo run --quiet --bin $bin
}
```

Notes:

- `run.sh` is a bash script, so PowerShell and Command Prompt cannot run
  it directly. Use the snippet above in PowerShell, or run `./run.sh <week>`
  from **Git Bash** (installed with Git for Windows) or from a
  **WSL** terminal (Appendix B).
- Week 14 (`ex20_multithreaded_web_server`) starts a web server that runs
  until you stop it with **Ctrl+C**, exactly as on Linux/macOS.

## Keeping Rust up to date, and uninstalling

- Update to the latest stable Rust at any time:

  ```powershell
  rustup update
  ```

- Remove Rust completely:

  ```powershell
  rustup self uninstall
  ```

  This removes the Rust toolchain (the `.cargo` and `.rustup` folders).
  The Microsoft C++ Build Tools from Step 1 are a separate product — if
  you also want those gone, remove them via **Settings → Apps** or the
  Visual Studio Installer.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `'rustc' is not recognized as an internal or external command` (same for `cargo`/`rustup`) | The shell is an old one opened before installation, or the PATH entry is missing. Open a **new** terminal and retry. If it still fails, check PATH: Start menu → search "Edit the system environment variables" → **Environment Variables…** → under *User variables* select **Path** → **Edit…** → **New…** → enter `%USERPROFILE%\.cargo\bin` → OK, OK → open a new terminal. If your shell is in VS Code, restart VS Code itself. |
| `error: linker 'link.exe' not found` when compiling | The MSVC C++ Build Tools from Step 1 are missing or incomplete. Install them with the **Desktop development with C++** workload ticked (or at minimum the latest MSVC x64/x86 build tools + a Windows SDK component), restart the PC if asked, then open a new terminal and compile again. |
| SmartScreen / antivirus blocks `rustup-init.exe` | Re-download it from the official links in Step 2 and check the file came from `rust-lang.org` / `win.rustup.rs`. For a SmartScreen prompt: **More info → Run anyway**. |
| `.\hello.exe` says "not found" in PowerShell | You must include the `.\` prefix in PowerShell, and you must be in the folder containing the `.exe`. Check with `dir *.exe`. |
| First `cargo run` seems stuck or very slow | Normal the first time — Cargo is downloading and compiling the toolchain components/dependencies over the internet. Later runs reuse the cache in `target\` and are fast. Give it a few minutes on a slow connection. |
| Build Tools installer asks for admin rights | Normal. The Build Tools installer manages system components, unlike rustup (per-user). Enter the administrator password at the UAC prompt, or ask whoever manages the PC/lab machine to install Step 1. |
| `rustup show` shows a `gnu` default host when you expected `msvc` | The default (MSVC) installation was customized. Set it back with `rustup set default-host x86_64-pc-windows-msvc` and `rustup toolchain install stable-x86_64-pc-windows-msvc`, then open a new terminal. See Appendix A. |

## Appendix A — MSVC vs GNU toolchain (reference)

Windows has two Rust ABIs:

- **MSVC** (`x86_64-pc-windows-msvc`) — the default and recommended one.
  Uses Microsoft's linker/libraries from Step 1 and interoperates best
  with other Windows software.
- **GNU** (`x86_64-pc-windows-gnu`) — uses MinGW/GCC-style tooling. No
  extra software is required for basic use, but many crates only compile
  once a full MSYS2/MinGW installation is also present.

You do not need to choose manually for this guide: rustup installs the
MSVC toolchain by default. The GNU toolchain is available on demand, e.g.:

```powershell
rustup toolchain install stable-gnu
```

## Appendix B — Alternative: install Rust inside WSL2 (Linux)

If you prefer a Linux environment on Windows, you can install Rust inside
**WSL2** (Windows Subsystem for Linux) instead of, or alongside, the native
Windows install above. This is also the environment in which this
repository's `run.sh` works unchanged.

1. In PowerShell **as Administrator**, run:

   ```powershell
   wsl --install
   ```

   Then restart the PC if prompted, and complete the Ubuntu setup on
   first launch.

2. Inside the Ubuntu/WSL terminal, install Rust the Linux way:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Follow the prompts (press Enter for the default installation), then
   close and reopen the WSL terminal and verify with `rustc --version`
   as in Step 3.

Note that WSL Rust is a *separate* Linux installation: its `cargo`
commands run inside WSL (paths look like `/home/<you>/...`), not in
PowerShell. Keep project files inside the Linux home folder rather than
under `/mnt/c/...` for the best build performance with Cargo.

## Official links

- Install Rust (download `rustup-init.exe`): <https://www.rust-lang.org/tools/install>
- Direct installer download: <https://win.rustup.rs/>
- rustup book — Windows MSVC prerequisites: <https://rust-lang.github.io/rustup/installation/windows-msvc.html>
- Microsoft C++ Build Tools: <https://visualstudio.microsoft.com/visual-cpp-build-tools/>
- Visual Studio downloads (Community / Build Tools): <https://visualstudio.microsoft.com/downloads/>
- VS Code: <https://code.visualstudio.com/>
- Rust getting started / the online book: <https://www.rust-lang.org/learn/get-started>
