//! 配置持久化 —— 复刻火山原程序的 `写配置项` / `读配置项` + `配置.ini`。
//!
//! 关键点（全部来自旧版真实行为）：
//! * 节名 `自编计算器4 - Rust重制`，键名 `结果`；
//!   为兼容老用户，读取时若新节没有值，会回落到旧节名 `自编计算器2火山重制版`；
//! * **落盘的是「十六进制编码后的 UTF-8/ANSI 字节」**，不是明文 ——
//!   旧版用 `字节集到十六进制文本 (文本到字节集 (...))`，读取时反向还原；
//! * 旧版路径是 `取当前目录 () + "/配置.ini"`，依赖工作目录。
//!   这里改为**可执行文件所在目录**，双击运行时不再受快捷方式起始位置影响。
//!
//! 修正缺陷⑤（坏配置直接把乱码灌进结果框）：解码失败时返回空串并保留原值备份。

use std::path::PathBuf;

pub const SECTION: &str = "自编计算器4 - Rust重制";
/// 旧版（火山工程 + 本工程早期版本）使用的节名，仅用于迁移读取。
pub const SECTION_LEGACY: &str = "自编计算器2火山重制版";
pub const KEY: &str = "结果";
const INI_NAME: &str = "配置.ini";

/// `配置.ini` 的完整路径：优先用 exe 所在目录。
pub fn ini_path() -> PathBuf {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    dir.join(INI_NAME)
}

/// 字节 → 大写十六进制文本（等价火山 `字节集到十六进制文本`）
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02X}", b));
    }
    s
}

/// 大写十六进制文本 → 字节（等价火山 `十六进制文本到字节集`）。
/// 长度为奇数或含非法字符时返回 `Err`。
pub fn hex_to_bytes(text: &str) -> Result<Vec<u8>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(Vec::new());
    }
    if t.len() % 2 != 0 {
        return Err("十六进制文本长度为奇数".to_string());
    }
    let b = t.as_bytes();
    let mut out = Vec::with_capacity(t.len() / 2);
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char)
            .to_digit(16)
            .ok_or_else(|| format!("非法十六进制字符：'{}'", b[i] as char))?;
        let lo = (b[i + 1] as char)
            .to_digit(16)
            .ok_or_else(|| format!("非法十六进制字符：'{}'", b[i + 1] as char))?;
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Ok(out)
}

/// 读 `[节] 键` 的原始字符串值。找不到返回 `None`。
fn read_raw_in(path: &PathBuf, section: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim_end_matches(['\r', '\n']);
        if line.starts_with('[') && line.ends_with(']') {
            in_section = &line[1..line.len() - 1] == section;
            continue;
        }
        if !in_section {
            continue;
        }
        if let Some(rest) = line.strip_prefix(KEY) {
            if let Some(v) = rest.strip_prefix('=') {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// 先读新节，再回落旧节（老版本升级上来时结果不丢）。
fn read_raw(path: &PathBuf) -> Option<String> {
    read_raw_in(path, SECTION)
        .filter(|s| !s.is_empty())
        .or_else(|| read_raw_in(path, SECTION_LEGACY))
}

/// 加载上次的结果文本。解码失败返回空串（修正⑤），不把垃圾灌进界面。
pub fn load_result() -> String {
    let path = ini_path();
    let raw = match read_raw(&path) {
        Some(r) => r,
        None => return String::new(),
    };
    if raw.is_empty() {
        return String::new();
    }
    match hex_to_bytes(&raw) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => {
            // 保留坏值备份，方便排查
            let bak = path.with_extension("ini.bad");
            let _ = std::fs::write(&bak, &raw);
            String::new()
        }
    }
}

/// 保存结果文本（编码成十六进制再写入）。
pub fn save_result(text: &str) -> Result<(), String> {
    let path = ini_path();
    let encoded = bytes_to_hex(text.as_bytes());
    let body = format!("[{}]\r\n{}={}\r\n", SECTION, KEY, encoded);
    std::fs::write(&path, body).map_err(|e| format!("写入 {} 失败：{}", path.display(), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let s = "1+1=2\r\n2+2=4\r\n";
        let h = bytes_to_hex(s.as_bytes());
        assert_eq!(hex_to_bytes(&h).unwrap(), s.as_bytes());
    }

    #[test]
    fn hex_rejects_bad() {
        assert!(hex_to_bytes("ABC").is_err());
        assert!(hex_to_bytes("ZZ").is_err());
        assert_eq!(hex_to_bytes("").unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn chinese_roundtrip() {
        let s = "正弦=0";
        let h = bytes_to_hex(s.as_bytes());
        assert_eq!(
            String::from_utf8(hex_to_bytes(&h).unwrap()).unwrap(),
            s
        );
    }
}
