/// 格式化字节大小
/// 
/// 将字节数转换为可读的字符串 (B, KB, MB, GB)
/// 
/// # 参数
/// 
/// * `bytes`: 字节大小
/// 
/// # 返回
/// 
/// * `String`: 格式化后的字符串
pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// 格式化百分比
/// 
/// 将 0-100 的浮点数格式化为百分比字符串。
/// 如果小于 1%，则显示为千分比 (‰)。
/// 
/// # 参数
/// 
/// * `percent`: 0-100 的百分比数值
/// 
/// # 返回
/// 
/// * `String`: 格式化后的字符串 (e.g., "12.50%", "5.00‰")
pub fn format_percent(percent: f32) -> String {
    if percent < 1.0 && percent > 0.0 {
        // 转换为千分比
        format!("{:.2}‰", percent * 10.0)
    } else {
        format!("{:.2}%", percent)
    }
}
