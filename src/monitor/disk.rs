use crate::config::Config;
use sysinfo::Disks;
use tracing::warn;

pub fn check(config: &Config) {
    let disks = Disks::new_with_refreshed_list();

    for disk in disks.list() {
        let total = disk.total_space() as f32;
        let available = disk.available_space() as f32;
        
        if total == 0.0 {
            continue;
        }

        let used_percent = (total - available) / total * 100.0;

        if used_percent > config.disk_threshold {
            warn!(
                "Disk usage high: {} {:.2}%",
                disk.mount_point().to_string_lossy(),
                used_percent
            );
        }
    }
}
