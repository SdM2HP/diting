use crate::config::Config;
use sysinfo::Disks;
use tracing::warn;

/// 检查磁盘使用情况
/// 
/// 遍历系统中所有挂载的磁盘分区，计算使用率
pub fn check(config: &Config) {
    // 刷新磁盘列表（每次调用都会重新获取，以防挂载点变更）
    let disks = Disks::new_with_refreshed_list();

    for disk in disks.list() {
        // 获取总空间和可用空间 (Bytes)
        let total = disk.total_space() as f32;
        let available = disk.available_space() as f32;
        
        // 忽略 0 字节的特殊分区
        if total == 0.0 {
            continue;
        }

        // 计算使用率百分比
        let used_percent = (total - available) / total * 100.0;

        // 如果超过阈值，记录警告日志
        if used_percent > config.disk_threshold {
            warn!(
                "Disk usage high: {} {:.2}%",
                disk.mount_point().to_string_lossy(),
                used_percent
            );
        }
    }
}
