mod config;
mod logger;
mod monitor;

use anyhow::Result;
use config::Config;
use monitor::Monitor;
use std::thread::sleep;
use std::time::Duration;
use tracing::info;

/// 主函数
/// 
/// 程序的入口点，负责初始化配置、日志和监控器，并进入主循环
fn main() -> Result<()> {
    // 加载配置
    // 如果加载失败，打印错误并退出
    let config = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to load configuration: {}", e);
            return Err(e);
        }
    };

    // 初始化日志系统
    // guard 必须被赋值给变量以保持生命周期
    let _guard = logger::init_logger(&config.log_dir, &config.log_file)?;

    info!("Starting server monitor...");
    info!("Configuration loaded: {:?}", config);

    // 初始化监控器
    let mut monitor = Monitor::new(config.clone());

    info!("Monitor initialized, entering main loop");

    // 主监控循环
    loop {
        // 执行单次监控检查
        monitor.run_once();

        // 休眠指定的时间间隔
        sleep(Duration::from_secs(config.interval));
    }
}
