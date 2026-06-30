build:
    cargo build --workspace

build-release:
    cargo build --workspace --release

check:
    cargo check --workspace

lint:
    cargo clippy --workspace -- -D warnings

test:
    cargo test --workspace

clean:
    cargo clean

# Run the CLI directly
run *args:
    cargo run -p omni-cli -- {{args}}
