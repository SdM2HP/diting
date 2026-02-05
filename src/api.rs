use axum::{
    routing::get,
    Router,
    Json,
    extract::State,
};
use std::sync::{Arc, RwLock};
use std::net::SocketAddr;
use crate::monitor::model::AppMetrics;
use tokio::net::TcpListener;
use tracing::info;

/// 共享状态类型，用于在 Monitor 和 HTTP Server 之间传递最新的监控数据
pub type SharedMetrics = Arc<RwLock<Option<AppMetrics>>>;

/// 启动 HTTP 服务
/// 
/// 监听指定端口，提供 /metrics 接口返回 JSON 格式的监控数据
pub async fn start_server(port: u16, metrics_state: SharedMetrics) {
    let app = Router::new()
        .route("/", get(root_handler))
        .route("/metrics", get(metrics_handler))
        .with_state(metrics_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("HTTP server listening on {}", addr);

    let listener = match TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Failed to bind HTTP port {}: {}", port, e);
            return;
        }
    };

    if let Err(e) = axum::serve(listener, app).await {
        tracing::error!("HTTP server error: {}", e);
    }
}

/// 根路由处理函数
/// 
/// 返回简单的欢迎信息
async fn root_handler() -> &'static str {
    "Diting Monitor Server is running. Visit /metrics to see data."
}

/// 监控数据处理函数
/// 
/// 返回最新的监控数据 (JSON)
async fn metrics_handler(State(state): State<SharedMetrics>) -> Json<Option<AppMetrics>> {
    // 读取共享状态中的最新数据
    // 使用 read() 获取读锁，克隆数据后返回
    let data = state.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
    Json(data)
}
