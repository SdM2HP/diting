use crate::config::Config;
use crate::monitor::model::SystemMetrics;
use sysinfo::System;
use tracing::{warn, info};

/// 检查系统级指标
/// 
/// 包括进程总数、文件描述符 (FD) 总数（部分系统支持）
pub fn check(sys: &System, config: &Config) -> SystemMetrics {
    // 获取当前运行的进程总数
    let process_count = sys.processes().len();

    info!("System Process Count: {}", process_count);

    if config.process_count_threshold > 0 && process_count > config.process_count_threshold as usize {
        warn!(
            "Process count high: {} (threshold: {})",
            process_count, config.process_count_threshold
        );
    }
    
    // 获取 FD 数量
    let mut fd_count = 0;

    #[cfg(target_os = "linux")]
    {
        use std::fs;
        if let Ok(contents) = fs::read_to_string("/proc/sys/fs/file-nr") {
            let parts: Vec<&str> = contents.split_whitespace().collect();
            if parts.len() >= 1 {
                if let Ok(used_fds) = parts[0].parse::<usize>() {
                    fd_count = used_fds;
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        // 使用 sysctl 命令获取打开的文件数
        let output = Command::new("sysctl")
            .arg("kern.num_files")
            .output();
            
        if let Ok(output) = output {
            let output_str = String::from_utf8_lossy(&output.stdout);
            // 输出格式通常为: kern.num_files: 1234
            if let Some(val_str) = output_str.split(": ").nth(1) {
                if let Ok(used_fds) = val_str.trim().parse::<usize>() {
                    fd_count = used_fds;
                }
            }
        }
    }

    if fd_count > 0 {
        info!("System Open FDs: {}", fd_count);
    }

    SystemMetrics {
        process_count,
        fd_count,
    }
}
