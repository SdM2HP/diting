use crate::config::Config;
use sysinfo::System;
use tracing::warn;

pub fn check(sys: &System, config: &Config) {
    let cpu_usage = sys.global_cpu_usage();

    if cpu_usage > config.cpu_threshold {
        warn!("CPU usage high: {:.2}%", cpu_usage);
    }
}
