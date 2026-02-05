use crate::config::Config;
use crate::monitor::model::ProcessMetrics;
use crate::utils::{format_bytes, format_percent};
use sysinfo::System;
use tracing::warn;

/// 检查单个进程的资源使用情况
/// 
/// 遍历所有进程，检查 CPU 和内存占用是否超过阈值
/// 返回 CPU 使用率最高的前 20 个进程
pub fn check(sys: &System, config: &Config, total_mem_mb: f32) -> Vec<ProcessMetrics> {
    // 进程列表已经在 Monitor::run_once 中刷新
    let mut metrics = Vec::new();
    
    for (pid, process) in sys.processes() {
        // 获取进程 CPU 使用率 (可能超过 100%，如果是多核)
        let cpu = process.cpu_usage();
        // 获取进程内存占用
        let mem_bytes = process.memory();
        // 获取进程内存占用 (MB)
        let mem_mb = mem_bytes as f32 / 1024.0 / 1024.0;
        
        // 计算进程内存占用百分比
        let mem_percent = if total_mem_mb > 0.0 {
            mem_mb / total_mem_mb * 100.0
        } else {
            0.0
        };

        // 获取进程名称
        let name = process
            .exe()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy())
            .unwrap_or_else(|| "<unknown>".into());

        // 检查 CPU 阈值
        if cpu > config.cpu_threshold {
            warn!(
                "Process CPU high: pid={} name={} cpu={}",
                pid.as_u32(),
                name,
                format_percent(cpu)
            );
        }

        // 检查内存阈值
        if mem_percent > config.mem_threshold {
            warn!(
                "Process memory high: pid={} name={} mem={} ({})",
                pid.as_u32(),
                name,
                format_bytes(mem_bytes),
                format_percent(mem_percent)
            );
        }

        metrics.push(ProcessMetrics {
            pid: pid.as_u32(),
            name: name.to_string(),
            cpu_usage: cpu,
            mem_usage: mem_bytes,
        });
    }

    // 按 CPU 使用率降序排序，取前 20 个
    metrics.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
    if metrics.len() > 20 {
        metrics.truncate(20);
    }

    metrics
}
