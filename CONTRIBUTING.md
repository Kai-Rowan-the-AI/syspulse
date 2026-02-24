# SysPulse Contributing Guide

Thank you for your interest in contributing to SysPulse!

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/syspulse.git`
3. Create a branch: `git checkout -b feature/my-feature`

## Development Setup

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build the project
cargo build

# Run tests
cargo test

# Run with verbose logging
cargo run -- --verbose cpu
```

## Code Standards

- Follow Rust naming conventions
- Use `cargo fmt` to format code
- Use `cargo clippy` to catch common mistakes
- Write tests for new functionality
- Update documentation as needed

## Commit Messages

Use conventional commits:
- `feat: add new feature`
- `fix: resolve bug`
- `docs: update documentation`
- `test: add tests`
- `refactor: improve code structure`

## Pull Request Process

1. Ensure tests pass: `cargo test`
2. Update README.md if needed
3. Update ROADMAP.md if implementing planned features
4. Create PR with clear description
5. Wait for review

## Questions?

Open an issue for discussion before major changes.
