# Contributing to DroneCAN Analyzer

Thank you for your interest in contributing! This document provides guidelines and instructions for contributing.

## Development Setup

1. **Install Rust** (1.75 or higher):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Clone the repository**:
   ```bash
   git clone https://github.com/yourusername/dronecan-analyzer
   cd dronecan-analyzer
   ```

3. **Build the project**:
   ```bash
   cargo build
   ```

4. **Run tests**:
   ```bash
   cargo test
   ```

## Code Style

We follow the standard Rust style guidelines:

- Use `rustfmt` for code formatting:
  ```bash
  cargo fmt
  ```

- Use `clippy` for linting:
  ```bash
  cargo clippy -- -D warnings
  ```

## Pull Request Process

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests and linting
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to your branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

## Testing Guidelines

- Write unit tests for new functionality
- Ensure all tests pass before submitting PR
- Add integration tests for end-to-end features
- Include benchmarks for performance-critical code

## Documentation

- Add doc comments for public APIs
- Update README.md for user-facing changes
- Add examples for new features

## Code Review

All submissions require review. We use GitHub pull requests for this purpose.

## License

By contributing, you agree that your contributions will be licensed under the MIT OR Apache-2.0 license.
