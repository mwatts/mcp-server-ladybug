FROM rust:1.94-slim AS builder

WORKDIR /app

# Copy manifests first for dependency caching
COPY Cargo.toml Cargo.lock ./

# Create dummy src to build dependencies
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release && rm -rf src

# Copy actual source and prompts
COPY src/ src/
COPY prompts/ prompts/

# Build the real binary (touch main.rs to force rebuild)
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/mcp-server-ladybug /usr/local/bin/mcp-server-ladybug

ENTRYPOINT ["mcp-server-ladybug"]
CMD ["--db-path", ":memory:"]
