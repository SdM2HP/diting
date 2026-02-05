use crate::config::Config;
use sysinfo::System;
use tracing::warn;

pub fn check(sys: &System, config: &Config, total_mem_mb: f32) {
    // Process list is already refreshed in Monitor::run_once
    
    for (pid, process) in sys.processes() {
        let cpu = process.cpu_usage();
        let mem_mb = process.memory() as f32 / 1024.0;
        
        let mem_percent = if total_mem_mb > 0.0 {
            mem_mb / total_mem_mb * 100.0
        } else {
            0.0
        };

        let name = process
            .exe()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy())
            .unwrap_or_else(|| "<unknown>".into());

        if cpu > config.cpu_threshold {
            warn!(
                "Process CPU high: pid={} name={} cpu={:.2}%",
                pid.as_u32(),
                name,
                cpu
            );
        }

        if mem_percent > config.mem_threshold {
            warn!(
                "Process memory high: pid={} name={} mem={:.2} MB ({:.2}%)",
                pid.as_u32(),
                name,
                mem_mb,
                mem_percent
            );
        }
    }
}
