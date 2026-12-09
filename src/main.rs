//! 自编计算器4 - Rust重制 —— Rust 重写版
//!
//! 用 Rust + eframe/egui 复刻原火山（Volcano）视窗程序的界面与三种计算模式，
//! 并修掉原版若干「静默出错值」的缺陷。详见 README.md。

// 关掉 Windows 控制台窗口。
//
// Rust 在 Windows 默认编译成 console 子系统（PE 头里 Subsystem=CONSOLE），
// 双击时系统会先分配一个控制台，于是界面前面挂着一个黑框。
// 加上这句就变成 GUI 子系统（Subsystem=WINDOWS），黑框不再出现。
//
// 代价：stdout/stderr 不再可见。本项目运行期没有任何 println/eprintln
// （只有 examples/ 下的调试工具会打印，而那些是单独编译的可执行文件，
// 不受这里影响），所以关掉没有任何损失。
//
// `debug_assertions` 判据的作用：`cargo run` 调试时仍保留控制台，
// 方便看 panic 信息；`cargo build --release` 出的正式 exe 才是无窗口的。
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use calc4::app::CalcApp;
use eframe::egui;
use std::path::PathBuf;

/// 软件版本号。**每次改代码都要在这里 +1**，并与 Cargo.toml / 迭代记录保持一致。
pub const APP_VERSION: &str = "4.3.1";
/// 完整显示名（窗口标题用）
pub const APP_NAME: &str = "自编计算器4 - Rust重制";

/// 结论文本用的粗体字体族名（定义在 lib 里，见 `lib.rs`）。
pub use calc4::FAMILY_BOLD;

/// 内置的思源黑体 Bold 子集（wght=700，OFL 可商用）。
///
/// egui 底层的 ab_glyph **不支持可变字体的字重轴**，也无法合成粗体，
/// 所以粗体必须在构建期「烤」成静态文件：见 `tools/make_bold_font.py`。
/// 打包进二进制后，运行不依赖系统装了什么字体。
const BOLD_TTF: &[u8] = include_bytes!("../assets/NotoSansSC-Bold-subset.ttf");

/// 常规字重的中文字体：优先系统思源黑体（OFL 可商用），退化到雅黑 / 黑体 / 宋体。
fn load_cjk_font() -> Option<(String, egui::FontData)> {
    const CANDIDATES: &[&str] = &[
        "C:/Windows/Fonts/NotoSansSC-VF.ttf", // 思源黑体（免费可商用）
        "C:/Windows/Fonts/msyh.ttc",          // 微软雅黑
        "C:/Windows/Fonts/simhei.ttf",        // 黑体
        "C:/Windows/Fonts/simsun.ttc",        // 宋体
    ];
    for p in CANDIDATES {
        let path = PathBuf::from(p);
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(&path) {
                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "cjk".to_string());
                return Some((name, egui::FontData::from_owned(bytes)));
            }
        }
    }
    None
}

fn main() -> eframe::Result<()> {
    let mut fonts = egui::FontDefinitions::default();

    // ── 粗体族（结论文本专用）──
    // 注意：egui 的 FontId 只有 size，没有 weight；想「变粗」必须换字体数据本身。
    fonts.font_data.insert(
        FAMILY_BOLD.to_owned(),
        egui::FontData::from_static(BOLD_TTF),
    );
    fonts.families.insert(
        egui::FontFamily::Name(FAMILY_BOLD.into()),
        vec![FAMILY_BOLD.to_owned()],
    );

    // ── 常规中文字体 ──
    if let Some((name, data)) = load_cjk_font() {
        fonts.font_data.insert(name.clone(), data);
        // 塞到比例字体首位，保证中文不回退成豆腐块
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().insert(0, name.clone());
        }
        // 粗体族末尾挂上常规字体兜底：子集外的生僻字仍能显示（只是不粗）
        fonts
            .families
            .entry(egui::FontFamily::Name(FAMILY_BOLD.into()))
            .or_default()
            .push(name);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([555.0, 857.0])
            .with_min_inner_size([420.0, 560.0])
            .with_resizable(true)
            .with_icon(load_icon())
            .with_title(format!("{} v{}", APP_NAME, APP_VERSION)),
        ..Default::default()
    };

    eframe::run_native(
        &format!("{} v{}", APP_NAME, APP_VERSION),
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(CalcApp::default()))
        }),
    )
}

/// 窗口/任务栏图标。`assets/icon.rgba` 是 `tools/make_icon.py` 生成的
/// 64×64 预乘 RGBA 原始数据，直接 include 进二进制，运行时不依赖外部文件。
fn load_icon() -> egui::IconData {
    const ICON_RGBA: &[u8] = include_bytes!("../assets/icon.rgba");
    const ICON_SIZE: u32 = 64;
    egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: ICON_SIZE,
        height: ICON_SIZE,
    }
}
