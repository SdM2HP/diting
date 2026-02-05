use crate::config::Config;
use sysinfo::System;
use tracing::warn;

pub fn check(sys: &System, config: &Config) {
    let total = sys.total_memory() as f32;
    let used = sys.used_memory() as f32;
    
    // Avoid division by zero, though total memory should not be 0
    if total == 0.0 {
        return;
    }

    let percent = used / total * 100.0;

    if percent > config.mem_threshold {
        warn!(
            "Memory usage high: {:.2}% (used {:.2} MB / total {:.2} MB)",
            percent,
            used / 1024.0,
            total / 1024.0
        );
    }
}
