use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "syspulse",
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = "A blazing-fast system performance monitoring CLI tool",
    long_about = "SysPulse monitors system metrics including CPU, memory, disk, and network usage. \
                  Features real-time dashboards, historical tracking, and exportable reports.",
    propagate_version = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Output format
    #[arg(short, long, global = true, value_enum, default_value = "table")]
    pub format: OutputFormat,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Show real-time system dashboard
    Dashboard {
        /// Refresh interval in milliseconds
        #[arg(short, long, default_value = "1000")]
        interval: u64,
    },

    /// Display CPU metrics
    Cpu {
        /// Show per-core statistics
        #[arg(short, long)]
        per_core: bool,
    },

    /// Display memory usage
    Memory {
        /// Show detailed breakdown
        #[arg(short, long)]
        detailed: bool,
    },

    /// Display disk usage
    Disk {
        /// Filter by filesystem type
        #[arg(short, long)]
        filesystem: Option<String>,
    },

    /// Display network statistics
    Network {
        /// Show only interfaces matching pattern
        #[arg(short, long)]
        interface: Option<String>,
    },

    /// Display running processes
    Processes {
        /// Sort by field
        #[arg(short, long, value_enum, default_value = "cpu")]
        sort: SortBy,

        /// Limit number of processes
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },

    /// Export metrics to file
    Export {
        /// Output file path
        #[arg(short, long)]
        output: String,

        /// Export format
        #[arg(short, long, value_enum, default_value = "json")]
        format: ExportFormat,
    },

    /// Show system information
    Info,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum OutputFormat {
    /// Human-readable table format
    Table,
    /// JSON format
    Json,
    /// Plain text format
    Plain,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum SortBy {
    /// Sort by CPU usage
    Cpu,
    /// Sort by memory usage
    Memory,
    /// Sort by process ID
    Pid,
    /// Sort by process name
    Name,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum ExportFormat {
    /// Export as JSON
    Json,
    /// Export as CSV
    Csv,
}
