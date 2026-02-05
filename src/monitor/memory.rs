use crate::config::Config;
use crate::monitor::model::{MemoryMetrics, SwapMetrics};
use sysinfo::System;
use tracing::{warn, info};

/// 检查内存和 Swap 使用情况
/// 
/// 监控物理内存和交换分区的使用率、已用量和剩余量
pub fn check(sys: &System, config: &Config) -> (MemoryMetrics, SwapMetrics) {
    // 获取物理内存信息
    let total_mem = sys.total_memory();
    let used_mem = sys.used_memory();
    let free_mem = total_mem - used_mem;
    
    // 获取 Swap 信息
    let total_swap = sys.total_swap();
    let used_swap = sys.used_swap();
    let free_swap = total_swap - used_swap;

    // 计算物理内存百分比
    let mem_percent = if total_mem > 0 {
        used_mem as f32 / total_mem as f32 * 100.0
    } else {
        0.0
    };

    if total_mem > 0 {
        info!(
            "Memory: {:.2}% (Used: {:.2} MB, Free: {:.2} MB, Total: {:.2} MB)",
            mem_percent,
            used_mem as f32 / 1024.0 / 1024.0,
            free_mem as f32 / 1024.0 / 1024.0,
            total_mem as f32 / 1024.0 / 1024.0
        );

        if mem_percent > config.mem_threshold {
            warn!("Memory usage high: {:.2}%", mem_percent);
        }
    }

    // 计算 Swap 百分比
    let swap_percent = if total_swap > 0 {
        used_swap as f32 / total_swap as f32 * 100.0
    } else {
        0.0
    };

    if total_swap > 0 {
        info!(
            "Swap: {:.2}% (Used: {:.2} MB, Free: {:.2} MB, Total: {:.2} MB)",
            swap_percent,
            used_swap as f32 / 1024.0 / 1024.0,
            free_swap as f32 / 1024.0 / 1024.0,
            total_swap as f32 / 1024.0 / 1024.0
        );

        if swap_percent > config.swap_threshold {
            warn!("Swap usage high: {:.2}%", swap_percent);
        }
    } else {
        info!("Swap: Not available or not enabled");
    }

    (
        MemoryMetrics {
            total: total_mem,
            used: used_mem,
            free: free_mem,
            used_percent: mem_percent,
        },
        SwapMetrics {
            total: total_swap,
            used: used_swap,
            free: free_swap,
            used_percent: swap_percent,
        }
    )
}
