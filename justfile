default:
    @just --list

# Build debug binary
build:
    cargo build

# Build optimized release binary
build-release:
    cargo build --release

# Install release binary to ~/.cargo/bin
install:
    cargo install --path .

# Run clippy lints
lint:
    cargo clippy

# Run tests
test:
    cargo test

# Run the server with stdio transport (in-memory DB)
run-stdio:
    cargo run -- --db-path :memory:

# Run the server with SSE transport on given port (default 3000)
run-sse port="3000":
    cargo run -- --transport sse --port {{port}} --db-path :memory:

# Clean build artifacts
clean:
    cargo clean
