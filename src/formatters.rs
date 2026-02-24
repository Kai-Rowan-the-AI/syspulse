use crate::metrics::*;
use comfy_table::{Table, modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL};
use owo_colors::OwoColorize;
use serde::Serialize;

/// Format metrics for different output formats
pub struct Formatter;

impl Formatter {
    /// Format system metrics as a pretty table
    pub fn table(metrics: &SystemMetrics) -> String {
        let mut output = String::new();

        // Header
        output.push_str(&format!(
            "\n{} {}\n",
            "SysPulse".bold().cyan(),
            format!("@ {}", metrics.timestamp.format("%Y-%m-%d %H:%M:%S UTC")).dimmed()
        ));
        output.push_str(&"═".repeat(60).dimmed().to_string());
        output.push('\n');

        // CPU Section
        output.push_str(&format!("\n{}\n", " CPU ".bold().on_blue().white()));
        let mut cpu_table = Table::new();
        cpu_table
            .set_header(vec!["Metric", "Value"])
            .set_modifiers(UTF8_ROUND_CORNERS)
            .set_content_arrangement(comfy_table::ContentArrangement::Dynamic);

        let usage_color = if metrics.cpu.usage_percent > 80.0 {
            metrics.cpu.usage_percent.to_string().red().to_string()
        } else if metrics.cpu.usage_percent > 50.0 {
            metrics.cpu.usage_percent.to_string().yellow().to_string()
        } else {
            metrics.cpu.usage_percent.to_string().green().to_string()
        };

        cpu_table.add_row(vec![
            "Usage",
            &format!("{}%", usage_color),
        ]);
        cpu_table.add_row(vec!["Cores", &metrics.cpu.core_count.to_string()]);
        cpu_table.add_row(vec!["Brand", &metrics.cpu.brand]);
        cpu_table.add_row(vec!["Frequency", &format!("{} MHz", metrics.cpu.frequency_mhz)]);
        output.push_str(&cpu_table.to_string());
        output.push('\n');

        // Memory Section
        output.push_str(&format!("\n{}\n", " Memory ".bold().on_green().white()));
        let mut mem_table = Table::new();
        mem_table
            .set_header(vec!["Metric", "Value", "Percentage"])
            .set_modifiers(UTF8_ROUND_CORNERS);

        let mem_usage_color = if metrics.memory.usage_percent > 80.0 {
            format!("{:.1}%", metrics.memory.usage_percent).red().to_string()
        } else if metrics.memory.usage_percent > 50.0 {
            format!("{:.1}%", metrics.memory.usage_percent).yellow().to_string()
        } else {
            format!("{:.1}%", metrics.memory.usage_percent).green().to_string()
        };

        mem_table.add_row(vec![
            "Total",
            &MemoryMetrics::format_bytes(metrics.memory.total_bytes),
            "",
        ]);
        mem_table.add_row(vec![
            "Used",
            &MemoryMetrics::format_bytes(metrics.memory.used_bytes),
            &mem_usage_color,
        ]);
        mem_table.add_row(vec![
            "Free",
            &MemoryMetrics::format_bytes(metrics.memory.free_bytes),
            "",
        ]);
        mem_table.add_row(vec![
            "Available",
            &MemoryMetrics::format_bytes(metrics.memory.available_bytes),
            "",
        ]);
        output.push_str(&mem_table.to_string());
        output.push('\n');

        // Disk Section
        output.push_str(&format!("\n{}\n", " Disks ".bold().on_magenta().white()));
        let mut disk_table = Table::new();
        disk_table
            .set_header(vec!["Mount", "Filesystem", "Total", "Used", "Free", "Usage"])
            .set_modifiers(UTF8_ROUND_CORNERS);

        for disk in &metrics.disks {
            let usage_str = format!("{:.1}%", disk.usage_percent);
            let colored_usage = if disk.usage_percent > 90.0 {
                usage_str.red().to_string()
            } else if disk.usage_percent > 70.0 {
                usage_str.yellow().to_string()
            } else {
                usage_str.green().to_string()
            };

            disk_table.add_row(vec![
                &disk.mount_point,
                &disk.filesystem,
                &MemoryMetrics::format_bytes(disk.total_bytes),
                &MemoryMetrics::format_bytes(disk.used_bytes),
                &MemoryMetrics::format_bytes(disk.free_bytes),
                &colored_usage,
            ]);
        }
        output.push_str(&disk_table.to_string());
        output.push('\n');

        // Network Section
        output.push_str(&format!("\n{}\n", " Network ".bold().on_cyan().white()));
        let mut net_table = Table::new();
        net_table
            .set_header(vec!["Interface", "RX", "TX", "Packets RX", "Packets TX"])
            .set_modifiers(UTF8_ROUND_CORNERS);

        for net in &metrics.networks {
            net_table.add_row(vec![
                &net.interface,
                &MemoryMetrics::format_bytes(net.received_bytes),
                &MemoryMetrics::format_bytes(net.transmitted_bytes),
                &net.received_packets.to_string(),
                &net.transmitted_packets.to_string(),
            ]);
        }
        output.push_str(&net_table.to_string());
        output.push('\n');

        // Load Average
        output.push_str(&format!("\n{}\n", " Load Average ".bold().on_yellow().black()));
        let mut load_table = Table::new();
        load_table
            .set_header(vec!["1 min", "5 min", "15 min"])
            .set_modifiers(UTF8_ROUND_CORNERS);

        load_table.add_row(vec![
            &format!("{:.2}", metrics.load_average.one_min),
            &format!("{:.2}", metrics.load_average.five_min),
            &format!("{:.2}", metrics.load_average.fifteen_min),
        ]);
        output.push_str(&load_table.to_string());
        output.push('\n');

        // Uptime
        let uptime_str = format_uptime(metrics.uptime);
        output.push_str(&format!("\n{} {}\n", "Uptime:".bold(), uptime_str));

        output
    }

    /// Format as JSON
    pub fn json<T: Serialize>(data: &T) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(data)
    }

    /// Format as plain text
    pub fn plain(metrics: &SystemMetrics) -> String {
        format!(
            "CPU: {:.1}% | Memory: {:.1}% ({}) | Load: {:.2} {:.2} {:.2}",
            metrics.cpu.usage_percent,
            metrics.memory.usage_percent,
            MemoryMetrics::format_bytes(metrics.memory.used_bytes),
            metrics.load_average.one_min,
            metrics.load_average.five_min,
            metrics.load_average.fifteen_min,
        )
    }

    /// Format process list as table
    pub fn process_table(processes: &[ProcessInfo], limit: usize) -> String {
        let mut table = Table::new();
        table
            .set_header(vec!["PID", "Name", "CPU %", "Memory", "Status", "Runtime"])
            .set_modifiers(UTF8_ROUND_CORNERS);

        for proc in processes.iter().take(limit) {
            let runtime = format_uptime(proc.runtime_seconds);
            table.add_row(vec![
                &proc.pid.to_string(),
                &proc.name,
                &format!("{:.1}", proc.cpu_percent),
                &MemoryMetrics::format_bytes(proc.memory_bytes),
                &proc.status,
                &runtime,
            ]);
        }

        table.to_string()
    }

    /// Format system info
    pub fn system_info(info: &SystemInfo) -> String {
        let mut output = String::new();
        output.push_str(&format!("\n{}\n", " System Information ".bold().on_blue().white()));

        let mut table = Table::new();
        table
            .set_header(vec!["Property", "Value"])
            .set_modifiers(UTF8_ROUND_CORNERS);

        table.add_row(vec!["Hostname", &info.hostname]);
        table.add_row(vec!["OS", &format!("{} {}", info.os_name, info.os_version)]);
        table.add_row(vec!["Kernel", &info.kernel_version]);
        table.add_row(vec!["CPU", &info.cpu_brand]);
        table.add_row(vec!["CPU Cores", &info.cpu_cores.to_string()]);
        table.add_row(vec!["Total Memory", &MemoryMetrics::format_bytes(info.total_memory)]);
        table.add_row(vec!["Boot Time", &format!("{}", chrono::DateTime::from_timestamp(info.boot_time as i64, 0).map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string()).unwrap_or_default())]);

        output.push_str(&table.to_string());
        output
    }
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if days > 0 {
        format!("{}d {}h {}m {}s", days, hours, minutes, secs)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}
