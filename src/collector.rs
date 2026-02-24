use crate::metrics::*;
use anyhow::Result;
use std::collections::HashMap;
use sysinfo::{CpuExt, DiskExt, NetworkExt, ProcessExt, System, SystemExt, get_current_pid};

/// System metrics collector
pub struct MetricsCollector {
    system: System,
    previous_network: HashMap<String, (u64, u64)>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        let mut previous_network = HashMap::new();
        for (interface, data) in system.networks() {
            previous_network.insert(
                interface.clone(),
                (data.received(), data.transmitted()),
            );
        }

        Self {
            system,
            previous_network,
        }
    }

    /// Refresh all system data
    pub fn refresh(&mut self) {
        self.system.refresh_all();
    }

    /// Collect complete system metrics
    pub fn collect(&mut self) -> SystemMetrics {
        self.refresh();

        SystemMetrics {
            timestamp: chrono::Utc::now(),
            cpu: self.collect_cpu(),
            memory: self.collect_memory(),
            disks: self.collect_disks(),
            networks: self.collect_networks(),
            load_average: self.collect_load_average(),
            uptime: self.system.uptime(),
        }
    }

    fn collect_cpu(&self) -> CpuMetrics {
        let cpus = self.system.cpus();
        let global_usage = cpus.iter().map(|c| c.cpu_usage()).sum::<f32>() / cpus.len() as f32;

        CpuMetrics {
            usage_percent: global_usage,
            core_count: cpus.len(),
            per_core_usage: Some(cpus.iter().map(|c| c.cpu_usage()).collect()),
            brand: cpus.first().map(|c| c.brand().to_string()).unwrap_or_default(),
            frequency_mhz: cpus.first().map(|c| c.frequency()).unwrap_or(0),
        }
    }

    fn collect_memory(&self) -> MemoryMetrics {
        let total = self.system.total_memory();
        let used = self.system.used_memory();
        let free = total - used;

        MemoryMetrics {
            total_bytes: total * 1024,
            used_bytes: used * 1024,
            free_bytes: free * 1024,
            available_bytes: self.system.available_memory() * 1024,
            usage_percent: (used as f32 / total as f32) * 100.0,
            swap_total: self.system.total_swap() * 1024,
            swap_used: self.system.used_swap() * 1024,
        }
    }

    fn collect_disks(&self) -> Vec<DiskMetrics> {
        self.system
            .disks()
            .iter()
            .map(|disk| {
                let total = disk.total_space();
                let available = disk.available_space();
                let used = total - available;

                DiskMetrics {
                    name: disk.name().to_string_lossy().to_string(),
                    mount_point: disk.mount_point().to_string_lossy().to_string(),
                    filesystem: disk.file_system().to_string_lossy().to_string(),
                    total_bytes: total,
                    used_bytes: used,
                    free_bytes: available,
                    usage_percent: if total > 0 {
                        (used as f32 / total as f32) * 100.0
                    } else {
                        0.0
                    },
                }
            })
            .collect()
    }

    fn collect_networks(&mut self) -> Vec<NetworkMetrics> {
        let mut networks = Vec::new();

        for (interface, data) in self.system.networks() {
            let (prev_rx, prev_tx) = self
                .previous_network
                .get(interface)
                .copied()
                .unwrap_or((0, 0));

            networks.push(NetworkMetrics {
                interface: interface.clone(),
                received_bytes: data.received().saturating_sub(prev_rx),
                transmitted_bytes: data.transmitted().saturating_sub(prev_tx),
                received_packets: data.packets_received(),
                transmitted_packets: data.packets_transmitted(),
                rx_errors: data.errors_on_received(),
                tx_errors: data.errors_on_transmitted(),
            });

            self.previous_network
                .insert(interface.clone(), (data.received(), data.transmitted()));
        }

        networks
    }

    fn collect_load_average(&self) -> LoadAverage {
        let load = self.system.load_average();
        LoadAverage {
            one_min: load.one,
            five_min: load.five,
            fifteen_min: load.fifteen,
        }
    }

    /// Collect process information
    pub fn collect_processes(&self, limit: usize) -> Vec<ProcessInfo> {
        self.system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string(),
                cmd: process.cmd().to_vec(),
                cpu_percent: process.cpu_usage(),
                memory_bytes: process.memory() * 1024,
                memory_percent: (process.memory() as f32 / self.system.total_memory() as f32) * 100.0,
                status: format!("{:?}", process.status()),
                runtime_seconds: process.run_time(),
                parent_pid: process.parent().map(|p| p.as_u32()),
            })
            .collect()
    }

    /// Get system information
    pub fn system_info(&self) -> SystemInfo {
        SystemInfo {
            hostname: System::host_name().unwrap_or_default(),
            os_name: System::name().unwrap_or_default(),
            os_version: System::os_version().unwrap_or_default(),
            kernel_version: System::kernel_version().unwrap_or_default(),
            cpu_brand: self.system.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default(),
            cpu_cores: self.system.cpus().len(),
            total_memory: self.system.total_memory() * 1024,
            boot_time: self.system.boot_time(),
        }
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
