use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use config::{Config as ConfigLoader, File};
use std::env;

/// 配置结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// CPU 使用率报警阈值 (0-100)
    pub cpu_threshold: f32,
    /// 内存使用率报警阈值 (0-100)
    pub mem_threshold: f32,
    /// Swap 使用率报警阈值 (0-100)
    pub swap_threshold: f32,
    /// 磁盘使用率报警阈值 (0-100)
    pub disk_threshold: f32,
    /// 检查间隔 (秒)
    pub interval: u64,
    /// 日志目录
    pub log_dir: String,
    /// 日志文件名
    pub log_file: String,
    /// 进程总数阈值 (如果超过则报警，0 表示不限制)
    pub process_count_threshold: u32,
    /// 网络连接数阈值 (0 表示不限制)
    pub net_conn_threshold: u32,
    /// 控制台日志级别 (trace, debug, info, warn, error)
    pub log_level_console: String,
    /// 文件日志级别 (trace, debug, info, warn, error)
    pub log_level_file: String,
    /// HTTP 服务端口
    pub http_port: u16,
}

impl Config {
    /// 加载配置
    pub fn load() -> Result<Self> {
        let run_mode = env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        let loader = ConfigLoader::builder()
            // 设置默认值
            .set_default("cpu_threshold", 80.0)?
            .set_default("mem_threshold", 75.0)?
            .set_default("swap_threshold", 80.0)?
            .set_default("disk_threshold", 85.0)?
            .set_default("interval", 10)?
            .set_default("log_dir", "logs")?
            .set_default("log_file", "server_alert.log")?
            .set_default("process_count_threshold", 0)?
            .set_default("net_conn_threshold", 0)?
            .set_default("log_level_console", "info")?
            .set_default("log_level_file", "info")?
            .set_default("http_port", 3000)?
            // 添加配置文件 (如果存在)
            // 支持 config.json, config.toml, config.yaml, config.ini 等
            .add_source(File::with_name("config").required(false))
            // 添加特定环境的配置 (例如 config.development.yaml)
            .add_source(File::with_name(&format!("config.{}", run_mode)).required(false))
            // 添加环境变量覆盖 (例如 APP_CPU_THRESHOLD=90)
            .add_source(config::Environment::with_prefix("APP"))
            .build()
            .context("Failed to build configuration")?;

        loader.try_deserialize().context("Failed to deserialize configuration")
    }
}
