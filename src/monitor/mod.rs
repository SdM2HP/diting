pub mod cpu;
pub mod disk;
pub mod memory;
pub mod process;

use crate::config::Config;
use sysinfo::{RefreshKind, System, CpuRefreshKind, ProcessesToUpdate, MemoryRefreshKind, ProcessRefreshKind};
use tracing::info;

pub struct Monitor {
    sys: System,
    config: Config,
    total_mem_mb: f32,
}

impl Monitor {
    pub fn new(config: Config) -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything())
                .with_processes(ProcessRefreshKind::everything()),
        );
        
        // Initial refresh
        sys.refresh_memory();
        sys.refresh_cpu_all();
        
        let total_mem_mb = sys.total_memory() as f32 / 1024.0;

        info!("Monitor initialized. Total memory: {:.2} MB", total_mem_mb);

        Self {
            sys,
            config,
            total_mem_mb,
        }
    }

    pub fn run_once(&mut self) {
        // Refresh system state
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        // Disk refresh creates new structs, handled inside disk check usually, 
        // or we can refresh list if we keep it in struct. 
        // sysinfo::Disks is separate from System in newer versions.

        cpu::check(&self.sys, &self.config);
        memory::check(&self.sys, &self.config);
        disk::check(&self.config); // Disks is separate
        process::check(&self.sys, &self.config, self.total_mem_mb);
    }
}
