use crate::config::Config;
use crate::monitor::model::DiskMetrics;
use crate::utils::{format_bytes, format_percent};
use sysinfo::Disks;
use tracing::warn;

/// 检查磁盘使用情况
/// 
/// 遍历系统中所有挂载的磁盘分区，计算使用率
pub fn check(config: &Config) -> Vec<DiskMetrics> {
    // 刷新磁盘列表（每次调用都会重新获取，以防挂载点变更）
    let disks = Disks::new_with_refreshed_list();
    let mut metrics_list = Vec::new();

    for disk in disks.list() {
        // 获取总空间和可用空间 (Bytes)
        let total = disk.total_space();
        let available = disk.available_space();
        
        // 忽略 0 字节的特殊分区
        if total == 0 {
            continue;
        }

        let total_f = total as f32;
        let available_f = available as f32;
        let used = total - available;
        
        // 计算使用率百分比
        let used_percent = (total_f - available_f) / total_f * 100.0;

        // 如果超过阈值，记录警告日志
        if used_percent > config.disk_threshold {
            warn!(
                "Disk usage high: {} {} (Used: {}, Total: {})",
                disk.mount_point().to_string_lossy(),
                format_percent(used_percent),
                format_bytes(used),
                format_bytes(total)
            );
        }

        metrics_list.push(DiskMetrics {
            name: disk.name().to_string_lossy().to_string(),
            mount_point: disk.mount_point().to_string_lossy().to_string(),
            total,
            used,
            free: available,
            used_percent,
        });
    }

    metrics_list
}
