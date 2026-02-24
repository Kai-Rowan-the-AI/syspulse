pub mod cli;
pub mod collector;
pub mod formatters;
pub mod metrics;

use crate::cli::{Cli, Commands, OutputFormat, SortBy};
use crate::collector::MetricsCollector;
use crate::formatters::Formatter;
use anyhow::Result;
use clap::Parser;
use owo_colors::OwoColorize;
use std::io::{self, Write};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize tracing
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_env_filter("debug")
            .init();
    }

    let mut collector = MetricsCollector::new();

    match cli.command {
        Commands::Dashboard { interval } => {
            run_dashboard(&mut collector, interval).await?;
        }
        Commands::Cpu { per_core } => {
            let metrics = collector.collect();

            if per_core {
                if let Some(ref per_core_usage) = metrics.cpu.per_core_usage {
                    println!("\n{}", " Per-Core CPU Usage ".bold().on_blue().white());
                    for (i, usage) in per_core_usage.iter().enumerate() {
                        let bar = render_bar(*usage, 30);
                        let colored_bar = if *usage > 80.0 {
                            bar.red().to_string()
                        } else if *usage > 50.0 {
                            bar.yellow().to_string()
                        } else {
                            bar.green().to_string()
                        };
                        println!("Core {:2}: [{}] {:.1}%", i, colored_bar, usage);
                    }
                }
            } else {
                match cli.format {
                    OutputFormat::Table => println!("{}", Formatter::table(&metrics)),
                    OutputFormat::Json => println!("{}", Formatter::json(&metrics.cpu)?),
                    OutputFormat::Plain => println!("CPU: {:.1}%", metrics.cpu.usage_percent),
                }
            }
        }
        Commands::Memory { detailed } => {
            let metrics = collector.collect();

            if detailed {
                println!("\n{}", " Detailed Memory Information ".bold().on_green().white());
                println!("Total:      {}", formatters::Formatter::format_bytes(&metrics.memory.total_bytes));
                println!("Used:       {} ({:.1}%)", formatters::Formatter::format_bytes(&metrics.memory.used_bytes), metrics.memory.usage_percent);
                println!("Free:       {}", formatters::Formatter::format_bytes(&metrics.memory.free_bytes));
                println!("Available:  {}", formatters::Formatter::format_bytes(&metrics.memory.available_bytes));
                println!("Swap Total: {}", formatters::Formatter::format_bytes(&metrics.memory.swap_total));
                println!("Swap Used:  {}", formatters::Formatter::format_bytes(&metrics.memory.swap_used));
            } else {
                match cli.format {
                    OutputFormat::Table => println!("{}", Formatter::table(&metrics)),
                    OutputFormat::Json => println!("{}", Formatter::json(&metrics.memory)?),
                    OutputFormat::Plain => println!("{}", Formatter::plain(&metrics)),
                }
            }
        }
        Commands::Disk { filesystem } => {
            let metrics = collector.collect();
            let disks: Vec<_> = metrics
                .disks
                .into_iter()
                .filter(|d| {
                    filesystem
                        .as_ref()
                        .map(|fs| d.filesystem.contains(fs))
                        .unwrap_or(true)
                })
                .collect();

            match cli.format {
                OutputFormat::Table => {
                    use comfy_table::{Table, modifiers::UTF8_ROUND_CORNERS};
                    let mut table = Table::new();
                    table
                        .set_header(vec!["Mount", "Filesystem", "Total", "Used", "Free", "Usage"])
                        .set_modifiers(UTF8_ROUND_CORNERS);

                    for disk in &disks {
                        table.add_row(vec![
                            &disk.mount_point,
                            &disk.filesystem,
                            &formatters::Formatter::format_bytes(&disk.total_bytes),
                            &formatters::Formatter::format_bytes(&disk.used_bytes),
                            &formatters::Formatter::format_bytes(&disk.free_bytes),
                            &format!("{:.1}%", disk.usage_percent),
                        ]);
                    }
                    println!("{}", table);
                }
                OutputFormat::Json => println!("{}", Formatter::json(&disks)?),
                OutputFormat::Plain => {
                    for disk in &disks {
                        println!("{}: {:.1}% used", disk.mount_point, disk.usage_percent);
                    }
                }
            }
        }
        Commands::Network { interface } => {
            let metrics = collector.collect();
            let networks: Vec<_> = metrics
                .networks
                .into_iter()
                .filter(|n| {
                    interface
                        .as_ref()
                        .map(|i| n.interface.contains(i))
                        .unwrap_or(true)
                })
                .collect();

            match cli.format {
                OutputFormat::Table => {
                    use comfy_table::{Table, modifiers::UTF8_ROUND_CORNERS};
                    let mut table = Table::new();
                    table
                        .set_header(vec!["Interface", "RX", "TX", "Packets RX", "Packets TX"])
                        .set_modifiers(UTF8_ROUND_CORNERS);

                    for net in &networks {
                        table.add_row(vec![
                            &net.interface,
                            &formatters::Formatter::format_bytes(&net.received_bytes),
                            &formatters::Formatter::format_bytes(&net.transmitted_bytes),
                            &net.received_packets.to_string(),
                            &net.transmitted_packets.to_string(),
                        ]);
                    }
                    println!("{}", table);
                }
                OutputFormat::Json => println!("{}", Formatter::json(&networks)?),
                OutputFormat::Plain => {
                    for net in &networks {
                        println!("{}: RX {}, TX {}",
                            net.interface,
                            formatters::Formatter::format_bytes(&net.received_bytes),
                            formatters::Formatter::format_bytes(&net.transmitted_bytes)
                        );
                    }
                }
            }
        }
        Commands::Processes { sort, limit } => {
            let mut processes = collector.collect_processes(limit * 2);

            // Sort processes
            match sort {
                SortBy::Cpu => processes.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap()),
                SortBy::Memory => processes.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
                SortBy::Pid => processes.sort_by(|a, b| a.pid.cmp(&b.pid)),
                SortBy::Name => processes.sort_by(|a, b| a.name.cmp(&b.name)),
            }

            processes.truncate(limit);

            match cli.format {
                OutputFormat::Table => println!("{}", Formatter::process_table(&processes, limit)),
                OutputFormat::Json => println!("{}", Formatter::json(&processes)?),
                OutputFormat::Plain => {
                    for proc in &processes {
                        println!("{} {} CPU:{:.1}% MEM:{}",
                            proc.pid,
                            proc.name,
                            proc.cpu_percent,
                            formatters::Formatter::format_bytes(&proc.memory_bytes)
                        );
                    }
                }
            }
        }
        Commands::Export { output, format } => {
            let metrics = collector.collect();

            let content = match format {
                crate::cli::ExportFormat::Json => Formatter::json(&metrics)?,
                crate::cli::ExportFormat::Csv => {
                    // Simple CSV export
                    format!(
                        "timestamp,cpu_usage,memory_usage,load_1m,load_5m,load_15m\n{},{:.2},{:.2},{:.2},{:.2},{:.2}",
                        metrics.timestamp,
                        metrics.cpu.usage_percent,
                        metrics.memory.usage_percent,
                        metrics.load_average.one_min,
                        metrics.load_average.five_min,
                        metrics.load_average.fifteen_min,
                    )
                }
            };

            std::fs::write(&output, content)?;
            println!("{} Exported metrics to {}", "✓".green().bold(), output);
        }
        Commands::Info => {
            let info = collector.system_info();
            println!("{}", Formatter::system_info(&info));
        }
    }

    Ok(())
}

async fn run_dashboard(collector: &mut MetricsCollector, interval_ms: u64) -> Result<()> {
    println!("{}", " SysPulse Real-time Dashboard ".bold().on_cyan().black());
    println!("{}", "Press Ctrl+C to exit".dimmed());
    println!();

    let interval = tokio::time::Duration::from_millis(interval_ms);

    loop {
        // Clear screen (ANSI escape code)
        print!("\x1B[2J\x1B[1;1H");
        io::stdout().flush()?;

        let metrics = collector.collect();
        println!("{}", Formatter::table(&metrics));

        tokio::time::sleep(interval).await;
    }
}

fn render_bar(percentage: f32, width: usize) -> String {
    let filled = ((percentage / 100.0) * width as f32) as usize;
    let filled = filled.min(width);
    let empty = width - filled;

    format!("{}{}",
        "█".repeat(filled),
        "░".repeat(empty)
    )
}
