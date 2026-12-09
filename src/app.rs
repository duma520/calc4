//! 界面 —— 逐像素复刻火山原窗口布局（client_size = 555 x 857）。
//!
//! 原控件布局（`@视窗.布局`，单位 px）：
//! ```text
//! 编辑框_结果    id=102  pos=  5,   6, 536, 664   多行 只读 右对齐 纵向滚动条 灰字
//! 编辑框_输入    id=101  pos=  5, 678, 536,  56   单行 右对齐
//! 选择框_普通模式 id=104  pos=  5, 742, 120,  32   按钮形式 选中
//! 按钮_清空      id=103  pos=445, 742,  96,  48
//! 选择框_HEXtoDEC id=105 pos=  5, 782, 120,  32
//! 选择框_DECtoHEX id=106 pos=  5, 822, 120,  32
//! ```

use crate::{config, hexcvt, parser};
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    HexToDec,
    DecToHex,
}

pub struct CalcApp {
    result: String,
    input: String,
    mode: Mode,
    /// 每行原始高度（用于把结果框滚到底）
    scroll_to_bottom: bool,
}

impl Default for CalcApp {
    fn default() -> Self {
        Self {
            result: config::load_result(),
            input: String::new(),
            mode: Mode::Normal,
            scroll_to_bottom: true,
        }
    }
}

impl CalcApp {
    fn persist(&self) {
        // 落盘失败不影响界面可用，只在状态栏提示
        let _ = config::save_result(&self.result);
    }

    /// 把一行结果追加到结果框（对应火山 `编辑框_结果.加入文本` + `加入文本行("")`）
    fn push_line(&mut self, line: &str) {
        if !self.result.is_empty() && !self.result.ends_with('\n') {
            self.result.push('\n');
        }
        self.result.push_str(line);
        self.result.push('\n');
        self.scroll_to_bottom = true;
    }

    /// 回车求值。返回 `None` 表示正常，`Some(msg)` 表示要弹出的错误。
    fn submit(&mut self) -> Option<String> {
        let expr = self.input.trim().to_string();
        if expr.is_empty() {
            return None;
        }
        self.input.clear();

        match self.mode {
            Mode::Normal => match parser::eval(&expr) {
                Ok(v) => {
                    let line = format!("{}={}", expr, parser::fmt_num(v));
                    self.push_line(&line);
                }
                Err(code) => {
                    // 修正①：旧版丢弃返回码，错误也照样显示 "=0"。现在明确提示。
                    let line = format!("{}=[错误 {}] {}", expr, code, parser::message(code));
                    self.push_line(&line);
                    self.persist();
                    return Some(format!("{}\n（错误码 {}）", parser::message(code), code));
                }
            },
            Mode::HexToDec => match hexcvt::hex_to_dec(&expr) {
                Ok(v) => {
                    let line = format!("{}→DEC={}", expr, v);
                    self.push_line(&line);
                }
                Err(e) => {
                    let line = format!("{}→DEC=[错误] {}", expr, e);
                    self.push_line(&line);
                    self.persist();
                    return Some(e);
                }
            },
            Mode::DecToHex => {
                let dec = expr.replace([',', '_', ' '], "");
                match dec.parse::<u64>() {
                    Ok(v) => {
                        let line = format!("{}→HEX={}", expr, hexcvt::dec_to_hex(v, 0));
                        self.push_line(&line);
                    }
                    Err(_) => {
                        let msg = "十进制数必须是 0 ~ 18446744073709551615 的整数".to_string();
                        let line = format!("{}→HEX=[错误] {}", expr, msg);
                        self.push_line(&line);
                        self.persist();
                        return Some(msg);
                    }
                }
            }
        }
        self.persist();
        None
    }
}

impl eframe::App for CalcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut pending_error: Option<String> = None;

        // 底部按钮区固定锚在窗口底部：自底向上排布，窗口再矮也不会把 DEC=>HEX 挤掉。
        egui::TopBottomPanel::bottom("footer")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(240, 240, 240))
                    .inner_margin(egui::Margin::symmetric(5.0, 5.0)),
            )
            .show(ctx, |ui| {
                // ── 布局改版（v4.1.0）──
                // 旧版：三个模式按钮竖着叠在左下，各 120px 宽，纵向吃掉 3 行，右侧大片空白，
                //       视觉上左重右轻、也不像一套控件。
                // 新版：三个模式按钮合成一行「分段控件」——等宽、贴合、只留一条外框，
                //       一眼看出它们是同一组互斥选项；清空按钮独立放右边，视觉权重对等。
                ui.add_space(2.0);

                // 先算可用宽度，三个模式按钮均分左侧 3/4，剩 1/4 给清空
                let avail = ui.available_width();
                let clear_w = 96.0_f32;
                let gap = 6.0_f32;
                let seg_w = ((avail - clear_w - gap * 2.0) / 3.0).floor().max(64.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0; // 分段之间贴合成一组

                    let cur = self.mode;
                    if mode_segment(ui, "普通模式", cur == Mode::Normal, seg_w, true, true) {
                        self.mode = Mode::Normal;
                    }
                    if mode_segment(ui, "HEX=>DEC", cur == Mode::HexToDec, seg_w, false, true) {
                        self.mode = Mode::HexToDec;
                    }
                    if mode_segment(ui, "DEC=>HEX", cur == Mode::DecToHex, seg_w, false, false) {
                        self.mode = Mode::DecToHex;
                    }

                    ui.add_space(gap * 2.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_sized(
                                [clear_w, 40.0],
                                egui::Button::new(
                                    egui::RichText::new("清空")
                                        .size(22.0)
                                        .family(egui::FontFamily::Name(
                                            crate::FAMILY_BOLD.into(),
                                        ))
                                        .color(egui::Color32::BLACK),
                                )
                                .fill(egui::Color32::from_rgb(245, 245, 245))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    egui::Color32::from_rgb(120, 120, 120),
                                )),
                            )
                            .clicked()
                        {
                            self.result.clear();
                            self.persist();
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(240, 240, 240))
                    .inner_margin(egui::Margin::same(5.0)),
            )
            .show(ctx, |ui| {
                // 结果框在上、输入框在下；输入框固定 46 高，剩余全给结果框。
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    let resp = ui.add_sized(
                        [ui.available_width(), 46.0],
                        egui::TextEdit::singleline(&mut self.input)
                            .font(egui::FontId::proportional(25.0))
                            .horizontal_align(egui::Align::RIGHT)
                            .hint_text(""),
                    );
                    resp.request_focus();
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        pending_error = self.submit();
                    } else if ui.input(|i| i.key_pressed(egui::Key::Enter)) && resp.has_focus() {
                        pending_error = self.submit();
                    }

                    ui.add_space(8.0);

                    // ── 结果框（只读、多行、右对齐、灰字、带滚动条） ──
                    // 外面套一层白底 + 深灰描边，复刻原版「编辑框_结果」的外观；
                    // 高度不再手算，直接吃掉剩余空间，窗口拉高拉矮都自适应。
                    let box_h = ui.available_height();
                    egui::Frame::none()
                        .fill(egui::Color32::WHITE)
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            egui::Color32::from_rgb(122, 122, 122),
                        ))
                        .inner_margin(egui::Margin::same(4.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height((box_h - 12.0).max(0.0));

                            // ── 滚动条修正（v4.3.0 / v4.3.1）──
                            // 旧版用 egui 默认的 ScrollStyle::floating：滚动条只在悬停时才浮出来
                            // （dormant_handle_opacity = 0，闲置时完全透明），所以「内容超出显示范围」
                            // 时右侧看着一片空白，用户根本不知道能滚。这是本版要修的根因。
                            //
                            // 现在换成 solid（实心、不透明、占位、不靠悬停），可见性仍用
                            // VisibleWhenNeeded：只有内容真的溢出时才出现滚动条。
                            // 这样空框/短内容时右侧是干净的白底，长内容时才出现竖条，
                            // 与用户诉求「超出显示范围的时候才要滚动条」一致。
                            //
                            // v4.3.1 补：solid() 默认 foreground_color = false，手柄取 bg_fill（浅灰）
                            // 在白底上等于隐形；必须改成前景色才是肉眼可辨的滚动条。
                            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                            ui.style_mut().spacing.scroll.bar_width = 12.0;
                            ui.style_mut().spacing.scroll.bar_outer_margin = 2.0;
                            // solid() 的 foreground_color = false，此时手柄颜色取 visuals.bg_fill
                            // （浅灰，画在白底上几乎看不见）。改成 true 让它用前景色（黑），
                            // 这才是「一眼能看见的滚动条」。
                            ui.style_mut().spacing.scroll.foreground_color = true;

                            egui::ScrollArea::vertical()
                                .id_source("result_scroll")
                                .max_height(ui.available_height())
                                // 内容宽度跟着可用宽度走（含自动让出滚动条占位），
                                // 超长数字才会在框内换行而不是被裁掉
                                .auto_shrink([false, false])
                                .stick_to_bottom(self.scroll_to_bottom)
                                .show(ui, |ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::TOP),
                                        |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(if self.result.is_empty() {
                                                        " "
                                                    } else {
                                                        self.result.as_str()
                                                    })
                                                    .size(25.0)
                                                    // 粗体黑色：原来是 (192,192,192) 浅灰，读数很吃力
                                                    .family(egui::FontFamily::Name(
                                                        crate::FAMILY_BOLD.into(),
                                                    ))
                                                    .color(egui::Color32::BLACK),
                                                )
                                                .wrap(),
                                            );
                                        },
                                    );
                                });
                        });
                    self.scroll_to_bottom = false;
                });
            });

        if let Some(msg) = pending_error {
            // 用模态窗口明确报错（旧版是静默出错值）
            ctx.request_repaint();
            show_error_dialog(ctx, &msg);
        }
    }
}

fn show_error_dialog(ctx: &egui::Context, msg: &str) {
    let mut open = true;
    egui::Window::new("计算出错")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new(msg).size(16.0));
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("知道了").clicked() {
                    ui.close_menu();
                }
            });
        });
}

/// 模式切换按钮，做成「分段控件」的一段（segmented control）。
///
/// 设计要点（v4.1.0 改版）：
/// * 三段等宽（`w` 由调用方按可用宽度均分），并排贴合，视觉上是一个整体；
/// * 只画外框，段与段之间靠填充色区分——选中段填充主题蓝、文字白色；
///   未选中段浅灰底、文字黑色；
/// * `first` / `last` 只负责把外轮廓的圆角做在两端，中间段是直角，拼起来才像一条。
fn mode_segment(
    ui: &mut egui::Ui,
    text: &str,
    selected: bool,
    w: f32,
    first: bool,
    last: bool,
) -> bool {
    const H: f32 = 34.0;
    const RADIUS: f32 = 6.0;
    const EDGE: egui::Color32 = egui::Color32::from_rgb(150, 160, 175);
    const FILL_SEL: egui::Color32 = egui::Color32::from_rgb(66, 133, 244);
    const FILL_UNSEL: egui::Color32 = egui::Color32::from_rgb(240, 242, 246);

    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, H), egui::Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();

    // 底色（悬停时给未选中段一点反馈）
    let fill = if selected {
        FILL_SEL
    } else if hovered {
        egui::Color32::from_rgb(226, 231, 240)
    } else {
        FILL_UNSEL
    };

    // 圆角矩形：两端各自带圆角，中间段直角
    let r = if first && last {
        egui::Rounding::same(RADIUS)
    } else if first {
        egui::Rounding {
            nw: RADIUS,
            sw: RADIUS,
            ne: 0.0,
            se: 0.0,
        }
    } else if last {
        egui::Rounding {
            ne: RADIUS,
            se: RADIUS,
            nw: 0.0,
            sw: 0.0,
        }
    } else {
        egui::Rounding::ZERO
    };

    painter.rect_filled(rect, r, fill);

    // 边框：外轮廓走全框，中间段只画右边一条分隔线（避免双线发粗）
    if first || last {
        let stroke = egui::Stroke::new(1.0_f32, EDGE);
        painter.rect_stroke(rect, r, stroke);
    }
    if !last {
        painter.line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, EDGE),
        );
    }

    // 文字：选中的用白色，未选中用黑色；统一粗体
    let color = if selected {
        egui::Color32::WHITE
    } else {
        egui::Color32::BLACK
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::new(15.0, egui::FontFamily::Name(crate::FAMILY_BOLD.into())),
        color,
    );

    resp.clicked()
}
