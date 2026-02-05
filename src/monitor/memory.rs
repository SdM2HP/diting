use crate::config::Config;
use sysinfo::System;
use tracing::{warn, info};

/// 检查内存和 Swap 使用情况
/// 
/// 监控物理内存和交换分区的使用率、已用量和剩余量
pub fn check(sys: &System, config: &Config) {
    // 获取物理内存信息
    let total_mem = sys.total_memory() as f32;
    let used_mem = sys.used_memory() as f32;
    let free_mem = total_mem - used_mem;
    
    // 获取 Swap 信息
    let total_swap = sys.total_swap() as f32;
    let used_swap = sys.used_swap() as f32;
    let free_swap = total_swap - used_swap;

    // 计算物理内存百分比
    if total_mem > 0.0 {
        let mem_percent = used_mem / total_mem * 100.0;
        
        info!(
            "Memory: {:.2}% (Used: {:.2} MB, Free: {:.2} MB, Total: {:.2} MB)",
            mem_percent,
            used_mem / 1024.0 / 1024.0,
            free_mem / 1024.0 / 1024.0,
            total_mem / 1024.0 / 1024.0
        );

        if mem_percent > config.mem_threshold {
            warn!("Memory usage high: {:.2}%", mem_percent);
        }
    }

    // 计算 Swap 百分比
    if total_swap > 0.0 {
        let swap_percent = used_swap / total_swap * 100.0;
        
        info!(
            "Swap: {:.2}% (Used: {:.2} MB, Free: {:.2} MB, Total: {:.2} MB)",
            swap_percent,
            used_swap / 1024.0 / 1024.0,
            free_swap / 1024.0 / 1024.0,
            total_swap / 1024.0 / 1024.0
        );

        if swap_percent > config.swap_threshold {
            warn!("Swap usage high: {:.2}%", swap_percent);
        }
    } else {
        info!("Swap: Not available or not enabled");
    }
}
