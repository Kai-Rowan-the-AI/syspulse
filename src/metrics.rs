use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// System-wide metrics snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub disks: Vec<DiskMetrics>,
    pub networks: Vec<NetworkMetrics>,
    pub load_average: LoadAverage,
    pub uptime: u64,
}

/// CPU metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuMetrics {
    pub usage_percent: f32,
    pub core_count: usize,
    pub per_core_usage: Option<Vec<f32>>,
    pub brand: String,
    pub frequency_mhz: u64,
}

/// Memory metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub available_bytes: u64,
    pub usage_percent: f32,
    pub swap_total: u64,
    pub swap_used: u64,
}

/// Disk metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskMetrics {
    pub name: String,
    pub mount_point: String,
    pub filesystem: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub usage_percent: f32,
}

/// Network interface metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkMetrics {
    pub interface: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
    pub received_packets: u64,
    pub transmitted_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
}

/// System load average
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadAverage {
    pub one_min: f64,
    pub five_min: f64,
    pub fifteen_min: f64,
}

/// Process information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cmd: Vec<String>,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub memory_percent: f32,
    pub status: String,
    pub runtime_seconds: u64,
    pub parent_pid: Option<u32>,
}

/// System information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub total_memory: u64,
    pub boot_time: u64,
}

impl SystemMetrics {
    pub fn new() -> Self {
        Self {
            timestamp: chrono::Utc::now(),
            cpu: CpuMetrics {
                usage_percent: 0.0,
                core_count: 0,
                per_core_usage: None,
                brand: String::new(),
                frequency_mhz: 0,
            },
            memory: MemoryMetrics {
                total_bytes: 0,
                used_bytes: 0,
                free_bytes: 0,
                available_bytes: 0,
                usage_percent: 0.0,
                swap_total: 0,
                swap_used: 0,
            },
            disks: Vec::new(),
            networks: Vec::new(),
            load_average: LoadAverage {
                one_min: 0.0,
                five_min: 0.0,
                fifteen_min: 0.0,
            },
            uptime: 0,
        }
    }
}

impl MemoryMetrics {
    /// Format bytes to human-readable string
    pub fn format_bytes(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        let mut size = bytes as f64;
        let mut unit_index = 0;

        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }

        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(MemoryMetrics::format_bytes(0), "0.00 B");
        assert_eq!(MemoryMetrics::format_bytes(1024), "1.00 KB");
        assert_eq!(MemoryMetrics::format_bytes(1024 * 1024), "1.00 MB");
        assert_eq!(MemoryMetrics::format_bytes(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn test_system_metrics_default() {
        let metrics = SystemMetrics::new();
        assert_eq!(metrics.cpu.usage_percent, 0.0);
        assert_eq!(metrics.memory.total_bytes, 0);
    }

    #[test]
    fn test_cpu_metrics_creation() {
        let cpu = CpuMetrics {
            usage_percent: 50.0,
            core_count: 8,
            per_core_usage: Some(vec![10.0, 20.0, 30.0, 40.0]),
            brand: "Test CPU".to_string(),
            frequency_mhz: 3000,
        };

        assert_eq!(cpu.usage_percent, 50.0);
        assert_eq!(cpu.core_count, 8);
        assert!(cpu.per_core_usage.is_some());
    }

    #[test]
    fn test_memory_metrics_calculation() {
        let mem = MemoryMetrics {
            total_bytes: 16_000_000_000,
            used_bytes: 8_000_000_000,
            free_bytes: 8_000_000_000,
            available_bytes: 8_000_000_000,
            usage_percent: 50.0,
            swap_total: 4_000_000_000,
            swap_used: 1_000_000_000,
        };

        assert_eq!(mem.usage_percent, 50.0);
        assert_eq!(MemoryMetrics::format_bytes(mem.total_bytes), "14.90 GB");
    }

    #[test]
    fn test_disk_metrics() {
        let disk = DiskMetrics {
            name: "sda1".to_string(),
            mount_point: "/".to_string(),
            filesystem: "ext4".to_string(),
            total_bytes: 500_000_000_000,
            used_bytes: 250_000_000_000,
            free_bytes: 250_000_000_000,
            usage_percent: 50.0,
        };

        assert_eq!(disk.mount_point, "/");
        assert_eq!(disk.usage_percent, 50.0);
    }

    #[test]
    fn test_network_metrics() {
        let net = NetworkMetrics {
            interface: "eth0".to_string(),
            received_bytes: 1_000_000,
            transmitted_bytes: 500_000,
            received_packets: 1000,
            transmitted_packets: 500,
            rx_errors: 0,
            tx_errors: 0,
        };

        assert_eq!(net.interface, "eth0");
        assert_eq!(net.received_bytes, 1_000_000);
    }

    #[test]
    fn test_load_average() {
        let load = LoadAverage {
            one_min: 1.5,
            five_min: 1.2,
            fifteen_min: 0.8,
        };

        assert_eq!(load.one_min, 1.5);
        assert_eq!(load.five_min, 1.2);
        assert_eq!(load.fifteen_min, 0.8);
    }

    #[test]
    fn test_process_info() {
        let proc = ProcessInfo {
            pid: 1234,
            name: "test_process".to_string(),
            cmd: vec!["test".to_string()],
            cpu_percent: 5.5,
            memory_bytes: 100_000_000,
            memory_percent: 1.0,
            status: "Running".to_string(),
            runtime_seconds: 3600,
            parent_pid: Some(1),
        };

        assert_eq!(proc.pid, 1234);
        assert_eq!(proc.name, "test_process");
        assert_eq!(proc.parent_pid, Some(1));
    }

    #[test]
    fn test_system_info() {
        let info = SystemInfo {
            hostname: "testhost".to_string(),
            os_name: "Linux".to_string(),
            os_version: "5.15".to_string(),
            kernel_version: "5.15.0".to_string(),
            cpu_brand: "AMD Ryzen".to_string(),
            cpu_cores: 8,
            total_memory: 32_000_000_000,
            boot_time: 1700000000,
        };

        assert_eq!(info.hostname, "testhost");
        assert_eq!(info.cpu_cores, 8);
    }
}
