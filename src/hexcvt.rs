//! HEX ⇄ DEC 转换 —— 对应火山 `数值转换类` 的两个方法：
//! * `十六进制文本到长整数`（底层 `Hex2U64`，允许 `0x` 前缀）
//! * `取长整数十六进制文本`（底层 `U64ToHexStr`，可指定最小宽度）
//!
//! 与旧版差异：旧版对非法输入静默返回 0，这里返回 `Err` 让界面明确提示。

/// 十六进制文本 → 长整数。接受可选的 `0x` / `0X` 前缀，大小写不敏感。
/// 超出 u64 范围或含非法字符时返回 `Err`。
pub fn hex_to_dec(text: &str) -> Result<u64, String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("请输入十六进制数".to_string());
    }
    let body = if let Some(rest) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        rest
    } else {
        t
    };
    if body.is_empty() {
        return Err("0x 后面缺少数字".to_string());
    }
    let mut v: u64 = 0;
    for ch in body.chars() {
        let d = match ch.to_digit(16) {
            Some(d) => d as u64,
            None => return Err(format!("非法十六进制字符：'{}'", ch)),
        };
        v = match v.checked_mul(16).and_then(|x| x.checked_add(d)) {
            Some(n) => n,
            None => return Err("超出 64 位无符号整数范围".to_string()),
        };
    }
    Ok(v)
}

/// 长整数 → 十六进制文本（大写，无 `0x` 前缀）。
/// `min_width` 为 0 时不补前导零 —— 与旧版 `所需要的最小宽度 = 0` 一致。
pub fn dec_to_hex(value: u64, min_width: usize) -> String {
    let s = format!("{:X}", value);
    if s.len() >= min_width {
        s
    } else {
        format!("{}{}", "0".repeat(min_width - s.len()), s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_accepts_prefix_and_case() {
        assert_eq!(hex_to_dec("FF").unwrap(), 255);
        assert_eq!(hex_to_dec("ff").unwrap(), 255);
        assert_eq!(hex_to_dec("0xFF").unwrap(), 255);
        assert_eq!(hex_to_dec("0Xff").unwrap(), 255);
        assert_eq!(hex_to_dec(" 10 ").unwrap(), 16);
    }

    #[test]
    fn hex_rejects_garbage() {
        assert!(hex_to_dec("").is_err());
        assert!(hex_to_dec("0x").is_err());
        assert!(hex_to_dec("GG").is_err());
        assert!(hex_to_dec("12 34").is_err());
    }

    #[test]
    fn hex_overflow_is_reported() {
        assert!(hex_to_dec("FFFFFFFFFFFFFFFF").is_ok());
        assert!(hex_to_dec("1FFFFFFFFFFFFFFFF").is_err());
    }

    #[test]
    fn dec_to_hex_matches_old_behavior() {
        assert_eq!(dec_to_hex(255, 0), "FF");
        assert_eq!(dec_to_hex(0, 0), "0");
        assert_eq!(dec_to_hex(255, 4), "00FF");
        assert_eq!(dec_to_hex(0, 4), "0000");
        assert_eq!(dec_to_hex(u64::MAX, 0), "FFFFFFFFFFFFFFFF");
    }
}
