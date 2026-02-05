use crate::config::Config;
use sysinfo::System;
use tracing::warn;

/// 检查全局 CPU 使用率
/// 
/// 读取 sysinfo 中计算好的全局 CPU 使用率，并与阈值比较
pub fn check(sys: &System, config: &Config) {
    // 获取全局 CPU 使用率 (0.0 - 100.0)
    let cpu_usage = sys.global_cpu_usage();

    // 如果超过阈值，记录警告日志
    if cpu_usage > config.cpu_threshold {
        warn!("CPU usage high: {:.2}%", cpu_usage);
    }
}
