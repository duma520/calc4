//! 自编计算器4 - Rust重制 —— Rust 重写版（库入口）
//!
//! 拆成库 + 二进制两层，好处是 `tests/` 里的回归用例可以直接 `use calc4::...`，
//! 不必启动图形界面。

pub mod app;
pub mod config;
pub mod hexcvt;
pub mod parser;

/// 粗体字体族的名字。
///
/// egui 的 `FontId` 只有字号、没有字重，想「变粗」只能换字体数据本身；
/// 所以 `main.rs` 会注册一个名叫 `bold` 的自定义族（思源黑体 wght=700 子集），
/// 想用粗体的地方通过 `egui::FontFamily::Name(FAMILY_BOLD.into())` 引用。
///
/// 放在库这一层，是因为 `app.rs` 属于 lib crate，访问不到 bin crate 里的常量。
pub const FAMILY_BOLD: &str = "bold";
