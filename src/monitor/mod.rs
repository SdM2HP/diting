pub mod cpu;
pub mod disk;
pub mod memory;
pub mod process;
pub mod network;
pub mod system;

use crate::config::Config;
use sysinfo::{RefreshKind, System, CpuRefreshKind, ProcessesToUpdate, MemoryRefreshKind, ProcessRefreshKind};
use tracing::info;

/// 监控器结构体
/// 
/// 负责持有系统状态和配置，并调度各个监控子模块
pub struct Monitor {
    /// 系统信息句柄 (sysinfo)
    sys: System,
    /// 应用配置
    config: Config,
    /// 系统总内存 (MB)，用于计算百分比
    total_mem_mb: f32,
}

impl Monitor {
    /// 创建一个新的 Monitor 实例
    /// 
    /// 初始化 sysinfo 系统，预加载 CPU、内存和进程信息
    pub fn new(config: Config) -> Self {
        // 创建 System 实例，指定需要刷新的信息类型以优化性能
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything()) // 刷新所有 CPU 信息
                .with_memory(MemoryRefreshKind::everything()) // 刷新内存和 Swap
                .with_processes(ProcessRefreshKind::everything()), // 刷新进程信息
        );
        
        // 首次刷新，建立 CPU 使用率的基准数据
        sys.refresh_memory();
        sys.refresh_cpu_all();
        
        // 计算总内存 (MB)
        let total_mem_mb = sys.total_memory() as f32 / 1024.0;

        info!("Monitor initialized. Total memory: {:.2} MB", total_mem_mb);

        Self {
            sys,
            config,
            total_mem_mb,
        }
    }

    /// 执行一次完整的监控检查
    /// 
    /// 依次刷新系统状态，并调用各个子模块的检查函数
    pub fn run_once(&mut self) {
        // 刷新系统状态 (CPU, 内存, 进程)
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        
        // 调用各个子模块
        cpu::check(&self.sys, &self.config);
        memory::check(&self.sys, &self.config);
        disk::check(&self.config); // 磁盘检查 (独立刷新)
        process::check(&self.sys, &self.config, self.total_mem_mb);
        network::check(&self.config); // 网络检查 (独立刷新)
        system::check(&self.sys, &self.config); // 系统级检查 (进程数, FDs)
    }
}
