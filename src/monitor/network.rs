use crate::config::Config;
use crate::monitor::model::NetworkMetrics;
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, TcpState};
use tracing::{warn, info};
use std::collections::HashMap;

/// 检查网络连接状态
/// 
/// 统计 TCP 和 UDP 的连接数，并按状态（LISTEN, ESTABLISHED, TIME_WAIT 等）分类
pub fn check(config: &Config) -> NetworkMetrics {
    // 获取 TCP 和 UDP 的 IPv4 和 IPv6 套接字信息
    let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto_flags = ProtocolFlags::TCP | ProtocolFlags::UDP;

    let sockets_info = match get_sockets_info(af_flags, proto_flags) {
        Ok(sockets) => sockets,
        Err(e) => {
            warn!("Failed to get socket info: {}", e);
            // Return empty metrics on error
            return NetworkMetrics {
                tcp_count: 0,
                udp_count: 0,
                total_conn: 0,
                state_counts: HashMap::new(),
            };
        }
    };

    let mut tcp_count = 0;
    let mut udp_count = 0;
    let mut state_counts: HashMap<String, u32> = HashMap::new();

    for socket in sockets_info {
        match socket.protocol_socket_info {
            netstat2::ProtocolSocketInfo::Tcp(tcp_info) => {
                tcp_count += 1;
                // 统计 TCP 状态
                let state_str = match tcp_info.state {
                    TcpState::Closed => "CLOSED",
                    TcpState::Listen => "LISTEN",
                    TcpState::SynSent => "SYN_SENT",
                    TcpState::SynReceived => "SYN_RECV",
                    TcpState::Established => "ESTABLISHED",
                    TcpState::FinWait1 => "FIN_WAIT1",
                    TcpState::FinWait2 => "FIN_WAIT2",
                    TcpState::CloseWait => "CLOSE_WAIT",
                    TcpState::Closing => "CLOSING",
                    TcpState::LastAck => "LAST_ACK",
                    TcpState::TimeWait => "TIME_WAIT",
                    _ => "UNKNOWN",
                };
                *state_counts.entry(state_str.to_string()).or_insert(0) += 1;
            }
            netstat2::ProtocolSocketInfo::Udp(_) => {
                udp_count += 1;
            }
        }
    }

    let total_conn = tcp_count + udp_count;

    info!(
        "Network: TCP={} UDP={} Total={} States={:?}",
        tcp_count, udp_count, total_conn, state_counts
    );

    // 检查是否超过总连接数阈值
    if config.net_conn_threshold > 0 && total_conn > config.net_conn_threshold {
        warn!(
            "Network connection count high: {} (threshold: {})",
            total_conn, config.net_conn_threshold
        );
    }

    NetworkMetrics {
        tcp_count,
        udp_count,
        total_conn,
        state_counts,
    }
}
