# Set up a development machine

You need Git, a C/C++ toolchain and Rust. Node and Tauri are not needed until work on the desktop app starts.

## 1. Install the tools

### Windows

1. Install Git from <https://git-scm.com/downloads/win>.
2. Download and run `rustup-init.exe` from <https://rustup.rs>. Accept the offer to install the Visual Studio C++ prerequisites if it appears.
3. Close and reopen your terminal.

### macOS

~~~sh
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
~~~

### Ubuntu or Debian

~~~sh
sudo apt update
sudo apt install -y build-essential curl git pkg-config
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
~~~

On macOS and Linux, open a new terminal afterwards.

## 2. Check the project

Run these from the project folder. The first command downloads the Rust version pinned in `rust-toolchain.toml`.

~~~sh
rustup toolchain install
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p photo-cli
~~~

The last command prints `photo-cli 0.1.0`.

## 3. Make the first commit

~~~sh
git init -b main
git add .
git status
git commit -m "Set up workspace"
~~~

Read the `git status` list before committing. It should contain no photos, databases or model files.

## 4. Editor

In VS Code, install the `rust-analyzer` extension and open the project folder.
