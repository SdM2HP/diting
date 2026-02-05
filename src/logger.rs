use anyhow::Result;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    fmt,
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter,
    Layer,
};

/// 初始化日志系统
/// 
/// 配置 tracing 以支持文件日志（按天滚动）和控制台输出
/// 
/// # 参数
/// 
/// * `log_dir`: 日志文件存储目录
/// * `file_name`: 日志文件名前缀
/// * `console_level`: 控制台日志级别
/// * `file_level`: 文件日志级别
/// 
/// # 返回
/// 
/// 返回一个 `WorkerGuard`，必须在 main 函数中持有它，否则异步日志将不会写入
pub fn init_logger(
    log_dir: &str,
    file_name: &str,
    console_level: &str,
    file_level: &str,
) -> Result<WorkerGuard> {
    // 创建按天滚动的日志追加器
    let file_appender = tracing_appender::rolling::daily(log_dir, file_name);
    // 使用非阻塞方式写入日志，避免阻塞主线程
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // 文件日志层：不使用 ANSI 颜色，写入文件
    let file_layer = fmt::layer()
        .with_ansi(false)
        .with_writer(non_blocking)
        .with_filter(EnvFilter::new(file_level));

    // 控制台日志层：输出到标准输出
    let std_layer = fmt::layer()
        .with_writer(std::io::stdout)
        .with_filter(EnvFilter::new(console_level));

    // 初始化订阅者，组合文件层和控制台层
    tracing_subscriber::registry()
        .with(file_layer)
        .with(std_layer)
        .init();

    Ok(guard)
}
