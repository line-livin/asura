

================================================================

# Asura

The asura

# WSL - Exchnage 
cd /mnt/e/< curet path >

# virtual space #

# cretae a lib that act as an another project 
cargo new asuran --lib   
cargo add --path ./asuran

cargo add asuran --path ./asuran -p asura

cargo new naraka --lib   
cargo add --path ./naraka

===========================================================

# Build

rustup target add x86_64-pc-windows-msvc
rustup target add x86_64-unknown-linux-gnu
rustup target add aarch64-unknown-linux-gnu
rustup target add aarch64-apple-darwin
rustup target add x86_64-apple-darwin

# windows
cargo build --release --target x86_64-pc-windows-msvc

#Linux
cargo build --release --target x86_64-unknown-linux-gnu

#mac
cargo build --release --target aarch64-apple-darwin

-------------------------------------------------

# check for errors without building an executable
cargo check

# build a debug executable
cargo build

# build an optimized release executable
cargo build --release

# run tests
cargo test

# install the CLI executable locally
cargo install --path .

asura --version
asura --help


================

# pre-request 
cargo install cargo-deb
cargo install cross

cross build --release --target aarch64-unknown-linux-gnu