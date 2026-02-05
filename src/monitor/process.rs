use crate::config::Config;
use sysinfo::System;
use tracing::warn;

/// 检查单个进程的资源使用情况
/// 
/// 遍历所有进程，检查 CPU 和内存占用是否超过阈值
pub fn check(sys: &System, config: &Config, total_mem_mb: f32) {
    // 进程列表已经在 Monitor::run_once 中刷新
    
    for (pid, process) in sys.processes() {
        // 获取进程 CPU 使用率 (可能超过 100%，如果是多核)
        let cpu = process.cpu_usage();
        // 获取进程内存占用 (MB)
        let mem_mb = process.memory() as f32 / 1024.0;
        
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
                "Process CPU high: pid={} name={} cpu={:.2}%",
                pid.as_u32(),
                name,
                cpu
            );
        }

        // 检查内存阈值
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
