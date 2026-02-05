use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// 应用监控指标总结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppMetrics {
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub swap: SwapMetrics,
    pub disk: Vec<DiskMetrics>,
    pub network: NetworkMetrics,
    pub system: SystemMetrics,
    /// 资源占用最高的进程列表
    pub top_processes: Vec<ProcessMetrics>,
}

/// CPU 指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuMetrics {
    /// 全局 CPU 使用率
    pub global_usage: f32,
    /// 各核心 CPU 使用率
    pub cores_usage: Vec<f32>,
}

/// 内存指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetrics {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub used_percent: f32,
}

/// Swap 指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapMetrics {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub used_percent: f32,
}

/// 磁盘指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskMetrics {
    pub name: String,
    pub mount_point: String,
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub used_percent: f32,
}

/// 网络指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkMetrics {
    pub tcp_count: u32,
    pub udp_count: u32,
    pub total_conn: u32,
    pub state_counts: HashMap<String, u32>,
}

/// 进程指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessMetrics {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub mem_usage: u64,
}

/// 系统级指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub process_count: usize,
    pub fd_count: usize,
}
