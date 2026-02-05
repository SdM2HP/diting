# Diting (谛听) - 服务器监控工具

Diting 是一个基于 Rust 编写的轻量级服务器资源监控工具。它能够实时监控服务器的 CPU、内存、Swap、磁盘、网络连接以及进程使用情况，并在资源使用超过预设阈值时记录日志报警。同时，它提供了一个 HTTP 接口，用于获取实时的监控数据。

## ✨ 功能特性

*   **多维度监控**：
    *   **CPU**: 监控全局 CPU 使用率及各核心使用率。
    *   **内存**: 监控物理内存使用率、已用量和剩余量。
    *   **Swap**: 监控交换分区使用率。
    *   **磁盘**: 监控各个挂载点的磁盘空间使用率。
    *   **网络**: 
        *   监控 TCP/UDP 连接总数。
        *   细粒度统计连接状态（如 LISTEN, ESTABLISHED, TIME_WAIT 等）。
    *   **系统**:
        *   监控系统进程总数。
        *   监控系统打开的文件描述符 (FD) 总数。
    *   **进程**: 识别高 CPU 或高内存占用的具体进程（Top 20）。
*   **HTTP API**:
    *   提供 `/metrics` 接口，返回 JSON 格式的实时监控数据，方便集成到其他仪表盘或系统。
*   **灵活配置**：
    *   支持多种配置文件格式（YAML, JSON, TOML, INI 等）。
    *   支持环境变量覆盖配置，便于容器化部署。
    *   支持多环境配置（如 `config.development.yaml`）。
    *   **支持分别配置控制台和文件的日志级别**。
*   **结构化日志**：
    *   使用 `tracing` 生态系统。
    *   支持日志文件按天自动轮转（Rolling File Appender）。
    *   同时输出到控制台和文件。
*   **高性能**：
    *   基于 `sysinfo` 和 `netstat2` 高效获取系统信息。
    *   复用系统上下文，最小化资源开销。
    *   HTTP 服务基于 `axum` 和 `tokio`，高并发且非阻塞。

## 📂 目录结构

```text
diting/
├── config.yaml          # 默认配置文件
├── logs/                # 日志文件输出目录
├── src/
│   ├── main.rs          # 程序入口 (Tokio Runtime)
│   ├── api.rs           # HTTP 服务接口实现
│   ├── config.rs        # 配置加载模块 (基于 config-rs)
│   ├── logger.rs        # 日志初始化模块 (基于 tracing)
│   └── monitor/         # 监控核心逻辑
│       ├── mod.rs       # Monitor 结构体与调度
│       ├── model.rs     # 监控数据结构定义 (DTOs)
│       ├── cpu.rs       # CPU 检查逻辑
│       ├── memory.rs    # 内存和 Swap 检查逻辑
│       ├── disk.rs      # 磁盘检查逻辑
│       ├── process.rs   # 单个进程资源检查逻辑
│       ├── network.rs   # 网络连接状态检查逻辑
│       └── system.rs    # 系统级指标（进程数、FD）检查逻辑
└── Cargo.toml           # 项目依赖定义
```

## 🚀 快速开始

### 前置要求

*   Rust 编译环境 (1.70+)

### 运行

直接使用 Cargo 运行：

```bash
cargo run
```

或者编译为二进制文件运行：

```bash
cargo build --release
./target/release/diting
```

## 🌐 HTTP API

程序启动后，默认在 3000 端口提供 HTTP 服务。

*   **获取监控数据**: `GET http://localhost:3000/metrics`
*   **响应格式**: JSON

**示例响应**:

```json
{
  "cpu": {
    "global_usage": 12.5,
    "cores_usage": [10.0, 15.0, 12.0, 13.0]
  },
  "memory": {
    "total": 17179869184,
    "used": 8589934592,
    "free": 8589934592,
    "used_percent": 50.0
  },
  "swap": { ... },
  "disk": [ ... ],
  "network": {
    "tcp_count": 50,
    "udp_count": 10,
    "total_conn": 60,
    "state_counts": {
      "ESTABLISHED": 20,
      "LISTEN": 10,
      "TIME_WAIT": 5
    }
  },
  "system": {
    "process_count": 300,
    "fd_count": 1200
  },
  "top_processes": [
    {
      "pid": 1234,
      "name": "code",
      "cpu_usage": 5.2,
      "mem_usage": 104857600
    },
    ...
  ]
}
```

## ⚙️ 配置说明

项目默认读取根目录下的 `config.yaml`。

```yaml
# CPU 使用率报警阈值 (%)
cpu_threshold: 80.0

# 内存使用率报警阈值 (%)
mem_threshold: 75.0

# Swap 使用率报警阈值 (%)
swap_threshold: 80.0

# 磁盘使用率报警阈值 (%)
disk_threshold: 85.0

# 进程总数报警阈值 (0 表示不限制)
process_count_threshold: 500

# 网络连接数报警阈值 (0 表示不限制)
net_conn_threshold: 1000

# 检查间隔 (秒)
interval: 10

# 日志目录
log_dir: "logs"

# 日志文件名 (按天轮转)
log_file: "monitor.log"

# 控制台日志级别 (trace, debug, info, warn, error)
log_level_console: "info"

# 文件日志级别 (trace, debug, info, warn, error)
log_level_file: "info"

# HTTP 服务端口
http_port: 3000
```
