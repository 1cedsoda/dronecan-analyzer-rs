# Build and Run Instructions

This guide provides complete instructions for building and running the DroneCAN Analyzer.

## Prerequisites

### Required
- **Rust**: Version 1.75 or higher
- **Cargo**: Comes with Rust
- **Git**: For cloning the repository

### Optional (for CAN interface support)
- **Linux**: With CAN support (socketcan)
- **CAN Hardware**: CAN interface or virtual CAN

## Installation

### 1. Install Rust

If you don't have Rust installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

### 2. Clone the Repository

```bash
git clone https://github.com/yourusername/dronecan-analyzer
cd dronecan-analyzer
```

### 3. Build the Project

#### Debug Build (faster compilation, slower execution)
```bash
cargo build
```

The binary will be at: `target/debug/dronecan`

#### Release Build (slower compilation, optimized execution)
```bash
cargo build --release
```

The binary will be at: `target/release/dronecan`

### 4. Run Tests

```bash
# Run all tests
cargo test --all

# Run tests with output
cargo test --all -- --nocapture

# Run tests for specific crate
cargo test -p dronecan-core
```

### 5. Install System-Wide (Optional)

```bash
cargo install --path crates/dronecan-cli
```

This installs the `dronecan` binary to `~/.cargo/bin/`

## Running the Tool

### Using the Binary Directly

```bash
# From project root (debug build)
./target/debug/dronecan --help

# From project root (release build)
./target/release/dronecan --help
```

### Using Cargo Run

```bash
# Run with cargo
cargo run --release -- --help

# Monitor command
cargo run --release -- monitor -i can0

# Generate sample data
cargo run --release -- generate sample.jsonl --count 1000
```

## Quick Test Workflow

### 1. Generate Sample Data

```bash
cargo run --release -- generate test_data.jsonl --count 5000 --nodes 10
```

###  2. Analyze the Data

```bash
cargo run --release -- analyze test_data.jsonl
```

### 3. Export to Different Formats

```bash
# Export to JSON
cargo run --release -- export test_data.jsonl output.json --format json

# Export to CSV
cargo run --release -- export test_data.jsonl output.csv --format csv
```

### 4. Replay the Log

```bash
cargo run --release -- replay test_data.jsonl --speed 2.0
```

## Setting Up Virtual CAN (Linux)

For testing without hardware:

```bash
# Load vcan kernel module
sudo modprobe vcan

# Create virtual CAN interface
sudo ip link add dev vcan0 type vcan
sudo ip link set up vcan0

# Verify
ip link show vcan0

# Now you can use vcan0
cargo run --release -- monitor -i vcan0
```

## Benchmarking

Run performance benchmarks:

```bash
cargo bench
```

This will run benchmarks and display performance metrics.

## Generate Documentation

```bash
# Generate and open API documentation
cargo doc --open --no-deps

# Generate documentation for all dependencies
cargo doc --open
```

## Code Quality Checks

### Run Clippy (Linter)

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### Format Code

```bash
# Check formatting
cargo fmt --all -- --check

# Apply formatting
cargo fmt --all
```

### Security Audit

```bash
# Install cargo-audit
cargo install cargo-audit

# Run audit
cargo audit
```

## Troubleshooting

### Build Errors

**Error**: "failed to parse manifest"
```bash
# Ensure you're in the project root
cd /path/to/dronecan-analyzer

# Clean and rebuild
cargo clean
cargo build --release
```

**Error**: "linker errors" or "cannot find library"
```bash
# Update Rust
rustup update

# Install build dependencies (Ubuntu/Debian)
sudo apt-get install build-essential pkg-config
```

### Runtime Errors

**Error**: "CAN interface not found"
```bash
# List available interfaces
ip link show

# Bring interface up
sudo ip link set can0 up type can bitrate 500000

# Or use virtual CAN
sudo modprobe vcan
sudo ip link add dev vcan0 type vcan
sudo ip link set up vcan0
```

**Error**: "Permission denied" accessing CAN
```bash
# Add user to dialout group
sudo usermod -a -G dialout $USER

# Log out and log back in for changes to take effect
```

## Development Workflow

### Iterative Development

```bash
# Quick check (no build)
cargo check

# Build and test
cargo build && cargo test

# Watch for changes (requires cargo-watch)
cargo install cargo-watch
cargo watch -x check -x test
```

### Running Examples

```bash
# Run basic parsing example
cargo run --example basic_parsing

# Run async monitoring example
cargo run --example async_monitoring
```

### Profiling

```bash
# Install flamegraph tools
cargo install flamegraph

# Generate flamegraph
cargo flamegraph --bin dronecan -- generate test.jsonl --count 10000
```

## Cross-Compilation

### For Different Targets

```bash
# Add target
rustup target add x86_64-unknown-linux-musl

# Build for target
cargo build --release --target x86_64-unknown-linux-musl
```

## Docker Build (Optional)

Create a `Dockerfile`:

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/dronecan /usr/local/bin/
CMD ["dronecan", "--help"]
```

Build and run:

```bash
docker build -t dronecan-analyzer .
docker run --rm dronecan-analyzer generate sample.jsonl --count 100
```

## Performance Optimization Tips

### 1. Use Release Builds
Always use `--release` for actual use:
```bash
cargo build --release
```

### 2. Profile-Guided Optimization (PGO)

```bash
# Build with instrumentation
RUSTFLAGS="-Cprofile-generate=/tmp/pgo-data" cargo build --release

# Run to collect profile data
./target/release/dronecan generate sample.jsonl --count 100000

# Build with profile data
RUSTFLAGS="-Cprofile-use=/tmp/pgo-data" cargo build --release
```

### 3. Link-Time Optimization
Already enabled in `Cargo.toml`:
```toml
[profile.release]
lto = true
```

## Continuous Integration

The project includes GitHub Actions CI/CD:

- Runs on push and pull requests
- Tests on multiple platforms
- Generates artifacts
- Runs benchmarks
- Checks code coverage

See `.github/workflows/ci.yml` for details.

## Getting Help

- **Documentation**: `cargo doc --open`
- **Examples**: Check `examples/` directory
- **Issues**: https://github.com/yourusername/dronecan-analyzer/issues
- **Discussions**: https://github.com/yourusername/dronecan-analyzer/discussions

## Next Steps

1. ✅ Build the project
2. ✅ Run tests to verify installation
3. ✅ Generate sample data
4. ✅ Try all CLI commands
5. ✅ Read the API documentation
6. ✅ Check out the examples
7. ✅ Start building your own tools!

Happy coding! 🦀
