use crate::config::Config;
use crate::monitor::model::CpuMetrics;
use crate::utils::format_percent;
use sysinfo::System;
use tracing::warn;

/// 检查全局 CPU 使用率
/// 
/// 读取 sysinfo 中计算好的全局 CPU 使用率，并与阈值比较
pub fn check(sys: &System, config: &Config) -> CpuMetrics {
    // 获取全局 CPU 使用率 (0.0 - 100.0)
    let global_usage = sys.global_cpu_usage();

    // 如果超过阈值，记录警告日志
    if global_usage > config.cpu_threshold {
        warn!("CPU usage high: {}", format_percent(global_usage));
    }

    let cores_usage: Vec<f32> = sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect();

    CpuMetrics {
        global_usage,
        cores_usage,
    }
}
