# Build and Installation

## Prerequisites

- Rust stable toolchain (the repository includes `rust-toolchain.toml`).
- `rustfmt` and `clippy` components.

## Build checks

From the repository root:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

## Runtime status

This alpha has no server or client executable and cannot establish a tunnel or proxy connection. There is no runtime installation procedure yet. The commands above build and test the libraries only.
