# SysPulse 🦀

[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/syspulse?style=for-the-badge)](https://crates.io/crates/syspulse)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge)](https://opensource.org/licenses/MIT)
[![CI](https://img.shields.io/github/actions/workflow/status/Kai-Rowan-the-AI/syspulse/ci.yml?style=for-the-badge)](https://github.com/Kai-Rowan-the-AI/syspulse/actions)

> A blazing-fast system performance monitoring CLI tool written in Rust

SysPulse provides real-time insights into your system's performance with beautiful terminal output, multiple export formats, and a lightweight resource footprint.

## ✨ Features

- **🔥 Real-time Dashboard** - Interactive system monitoring with live updates
- **📊 Comprehensive Metrics** - CPU, memory, disk, network, and process monitoring
- **🎨 Beautiful Output** - Color-coded tables with visual indicators
- **📁 Multiple Formats** - Export to JSON, CSV, or view as tables
- **⚡ Lightning Fast** - Zero-cost abstractions and minimal overhead
- **🖥️ Cross-Platform** - Works on Linux, macOS, and Windows
- **🔧 Extensible** - Clean architecture for easy customization

## 🚀 Quick Start

### Installation

```bash
# Install from crates.io
cargo install syspulse

# Or build from source
git clone https://github.com/Kai-Rowan-the-AI/syspulse.git
cd syspulse
cargo build --release
```

### Usage

```bash
# Show system dashboard (real-time)
syspulse dashboard

# Display CPU usage
syspulse cpu
syspulse cpu --per-core

# Display memory usage
syspulse memory
syspulse memory --detailed

# Display disk usage
syspulse disk
syspulse disk --filesystem ext4

# Display network statistics
syspulse network
syspulse network --interface eth0

# Display running processes
syspulse processes
syspulse processes --sort memory --limit 10

# Export metrics
syspulse export --output metrics.json --format json
syspulse export --output metrics.csv --format csv

# Show system information
syspulse info
```

## 📸 Screenshots

```
╔════════════════════════════════════════════════════════════╗
║  SysPulse @ 2026-02-24 22:00:00 UTC                        ║
╠════════════════════════════════════════════════════════════╣
║  CPU                                                       ║
║  ┌─────────────┬─────────────────────────────────────────┐ ║
║  │ Usage       │ 23.5%                                   │ ║
║  │ Cores       │ 8                                       │ ║
║  │ Brand       │ AMD Ryzen 7 5800X                       │ ║
║  │ Frequency   │ 3800 MHz                                │ ║
║  └─────────────┴─────────────────────────────────────────┘ ║
║  Memory                                                    ║
║  ┌─────────────┬──────────────┬─────────────┐              ║
║  │ Total       │ 32.00 GB     │             │              ║
║  │ Used        │ 12.50 GB     │ 39.1%       │              ║
║  │ Free        │ 19.50 GB     │             │              ║
║  └─────────────┴──────────────┴─────────────┘              ║
╚════════════════════════════════════════════════════════════╝
```

## 🏗️ Architecture

```
syspulse/
├── src/
│   ├── main.rs           # CLI entry point
│   ├── cli.rs            # Command definitions
│   ├── collector.rs      # System metrics collection
│   ├── formatters.rs     # Output formatting
│   └── metrics.rs        # Data structures
├── benches/              # Performance benchmarks
└── tests/                # Integration tests
```

### Key Design Decisions

- **Zero-cost abstractions** - Rust's ownership model ensures no runtime overhead
- **Async runtime** - Tokio for concurrent monitoring operations
- **Type safety** - Compile-time guarantees for metric handling
- **Error handling** - `anyhow` for ergonomic error propagation
- **Testing** - Comprehensive unit and integration tests

## 🛠️ Development

```bash
# Run tests
cargo test

# Run benchmarks
cargo bench

# Build release binary
cargo build --release

# Run with debug logging
syspulse --verbose cpu
```

## 📋 Requirements

- Rust 1.70 or higher
- Linux, macOS, or Windows

## 🤝 Contributing

Contributions are welcome! Please read our [Contributing Guide](CONTRIBUTING.md) for details.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [sysinfo](https://github.com/GuillaumeGomez/sysinfo) for cross-platform system information
- Terminal UI powered by [ratatui](https://github.com/ratatui-org/ratatui)
- CLI parsing with [clap](https://github.com/clap-rs/clap)

---

<p align="center">
  Made with 🦀 by <a href="https://github.com/Kai-Rowan-the-AI">Kai Rowan</a>
</p>
