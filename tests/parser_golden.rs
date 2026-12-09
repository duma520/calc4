//! 解析器回归测试 —— **基准值全部来自原火山程序实测**。
//!
//! 采集方式：把原 `MathExpressionCalc.cpp`（GBK→UTF-8）用 g++ 编成
//! `parsetest.exe`，逐条喂表达式记录 `rc` 与 `val`。因此下面的期望值
//! 不是「我觉得应该这样」，而是**旧程序真的算出来的值**。
//!
//! 只有在 `FIX` 标记的用例里，期望值才与旧版**故意不同**（那正是本次修的 bug）。

use calc4::parser::{self, *};

#[allow(clippy::approx_constant)]
const PI: f64 = 3.14159265358979323846;

fn ok(expr: &str) -> f64 {
    parser::eval(expr).unwrap_or_else(|e| panic!("期望 {} 成功，实际错误码 {}", expr, e))
}

fn err(expr: &str) -> i32 {
    match parser::eval(expr) {
        Ok(v) => panic!("期望 {} 报错，实际得到 {}", expr, v),
        Err(e) => e,
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

// ───────────────────────── 基本四则 ─────────────────────────
#[test]
fn basic_arithmetic() {
    assert_eq!(ok("1+1"), 2.0);
    assert_eq!(ok("2*3"), 6.0);
    assert_eq!(ok("10/4"), 2.5);
    assert_eq!(ok("2^10"), 1024.0);
    assert_eq!(ok("7%3"), 1.0);
    assert_eq!(ok("-5+3"), -2.0);
    assert_eq!(ok("+5"), 5.0);
    assert_eq!(ok("1+2*3"), 7.0);
}

// ───────────────────────── 函数（旧版实测值） ─────────────────────────
#[test]
fn functions_match_old_output() {
    assert!(close(ok("sin(0)"), 0.0));
    assert!(close(ok("sqrt(16)"), 4.0));
    assert!(close(ok("lg(100)"), 2.0));
    assert!(close(ok("ln(1)"), 0.0));
    assert!(close(ok("ceil(1.2)"), 2.0));
    assert!(close(ok("floor(1.8)"), 1.0));
    assert!(close(ok("round(2.5)"), 3.0));
}

/// 无括号的函数叠加 —— 原版的核心特色，必须完全保留
#[test]
fn function_stacking_without_parens() {
    assert!(close(ok("sin sin 0"), 0.0));
    assert!(close(ok("sin(sin(0))"), 0.0));
    assert!(close(ok("arcsin sin 0.5"), 0.5));
    assert!(close(ok("sin sin sin sin sin sin sin sin 0"), 0.0));
}

// ───────────────────────── Pi ─────────────────────────
#[test]
fn pi_literal_is_case_insensitive() {
    assert!(close(ok("Pi"), PI));
    assert!(close(ok("pi"), PI));
    assert!(close(ok("2Pi"), 2.0 * PI));
    assert!(close(ok("2pi"), 2.0 * PI));
    assert!(close(ok("-Pi"), -PI));
}

#[test]
fn pi_error_codes_match_old() {
    assert_eq!(err("Pi2"), 8);   // 数字粘连
    assert_eq!(err("Pi("), 3);   // Pi 右侧遇左括号
    assert_eq!(err("PiPi"), 4);  // 两个 Pi 相连
}

// ───────────────────────── 隐式乘法 / 空格 ─────────────────────────
#[test]
fn implicit_multiplication() {
    assert_eq!(ok("1 + 2"), 3.0);
    assert_eq!(ok("2(3)"), 6.0);
    assert_eq!(ok("(1+2)(3+4)"), 21.0);
    assert!(close(ok("2sqrt(9)"), 6.0));
    assert!(close(ok("1+2 Pi"), 1.0 + 2.0 * PI));
}

// ───────────────────────── 优先级（逐条对照旧版） ─────────────────────────
#[test]
fn precedence_matches_old() {
    assert_eq!(ok("2+3^2"), 11.0);
    assert_eq!(ok("-2^2"), -4.0); // 一元负号先于幂 —— 旧版就是这个语义
    assert_eq!(ok("2^2+1"), 5.0);
    assert_eq!(ok("2*3^2"), 18.0);
    assert_eq!(ok("10%3^2"), 1.0);
    assert_eq!(ok("2^3*2"), 16.0);
    assert_eq!(ok("1-2-3"), -4.0);
    assert_eq!(ok("8/4/2"), 1.0);
    assert_eq!(ok("2-3+4"), 3.0);
    assert_eq!(ok("100/10*2"), 20.0);
    assert_eq!(ok("-(2+3)"), -5.0);
    assert_eq!(ok("((((((((((1))))))))))"), 1.0);
    assert_eq!(ok("1+((2*3))"), 7.0);
}

#[test]
fn long_chain() {
    let e = std::iter::repeat("1").take(20).collect::<Vec<_>>().join("+");
    assert_eq!(ok(&e), 20.0);
}

// ───────────────────────── 旧版错误码（保持不变） ─────────────────────────
#[test]
fn legacy_error_codes_unchanged() {
    assert_eq!(err("abc"), 5);       // 未知函数
    assert_eq!(err("1..2"), 8);      // 数字粘连？实测 8
    assert_eq!(err("1+"), 10);       // 不完整
    assert_eq!(err("+*3"), 6);       // 运算符粘连
    assert_eq!(err("sqrt"), 9);      // 缺操作数
    assert_eq!(err("2^3^2"), 7);     // 乘幂符连用
    assert_eq!(err("1 2"), 8);       // 数字粘连
    assert_eq!(err(""), 10);
    assert_eq!(err("()"), 10);
    assert_eq!(err("sin"), 9);
    assert_eq!(err("sin+1"), 6);     // 函数后面直接跟运算符 → 粘连
    assert_eq!(err("sin()"), 10);
    assert_eq!(err("asin(2)"), 5);   // 函数表里没有 asin，只有 arcsin → 旧版 5
    assert_eq!(err("1+中文"), 1);    // 非 ASCII
    assert_eq!(err("一"), 1);
    assert_eq!(err("1+２"), 1);      // 全角
}

// ───────────────────────── 本次修复的缺陷（期望值与旧版不同） ─────────────────────────
// FIX ① 括号不平衡：旧版 rc=0 给出 3，现在必须报错
// 注：`(` / `(((` / `)` 旧版一律笼统报 10，现在能分清是缺括号还是多括号，
//     错误码因此从 10 变为 11 / 12 —— 这是修复①附带的精度提升，不是回归。
#[test]
fn fix_missing_rparen() {
    assert_eq!(err("(1+2"), E_MISSING_RPAREN);
    assert_eq!(err("1+(2"), E_MISSING_RPAREN);
    assert_eq!(err("((1+2)"), E_MISSING_RPAREN);
    assert_eq!(err("("), E_MISSING_RPAREN);
    assert_eq!(err("((("), E_MISSING_RPAREN);
}

#[test]
fn fix_extra_rparen() {
    assert_eq!(err("1+2)"), E_EXTRA_RPAREN);
    assert_eq!(err("1+(2))"), E_EXTRA_RPAREN);
    assert_eq!(err(")"), E_EXTRA_RPAREN);
}

// FIX ② 尾部垃圾：旧版 `1+2)xyz` → rc=0 val=3（把 xyz 静默吞掉）
#[test]
fn fix_trailing_garbage() {
    assert_eq!(err("1+2)xyz"), E_EXTRA_RPAREN);
}

// FIX ③ 除零 / 域错误：旧版静默返回 inf / nan
#[test]
fn fix_division_by_zero() {
    assert_eq!(err("1/0"), E_DIV_ZERO);
    assert_eq!(err("0/0"), E_DIV_ZERO);
    assert_eq!(err("5%0"), E_DIV_ZERO);
}

#[test]
fn fix_non_finite_result() {
    assert_eq!(err("sqrt(-1)"), E_DOMAIN);
    assert_eq!(err("ln(0)"), E_DOMAIN);
    assert_eq!(err("lg(-5)"), E_DOMAIN);
    assert_eq!(err("2^3599"), E_DOMAIN);       // 溢出成 inf
    assert_eq!(err("1e8127"), E_DOMAIN);
}

#[test]
fn fix_domain_message_stack() {
    // 13 个函数叠满 → 旧版 rc=0 val=nan，现在必须报域错误
    let e = "sin cos tan sqrt arcsin arccos arctan lg ln exp ceil floor round 0.5";
    assert_eq!(err(e), E_DOMAIN);
}

// FIX ④ 运算符后跟一元负号：旧版 `2*-3` / `2--3` 报 6（粘连）
#[test]
fn fix_unary_after_operator() {
    assert_eq!(ok("2*-3"), -6.0);
    assert_eq!(ok("2--3"), 5.0);
    assert_eq!(ok("2+-3"), -1.0);
    assert_eq!(ok("2^-1"), 0.5);
    assert_eq!(ok("-2*3"), -6.0); // 旧版也支持，不能退步
}

// FIX ⑤ 嵌套深度上限
#[test]
fn fix_depth_limit() {
    let deep = format!("{}1{}", "(".repeat(200), ")".repeat(200));
    assert_eq!(err(&deep), E_TOO_DEEP);
}

// ───────────────────────── 数值格式 ─────────────────────────
#[test]
fn number_formatting() {
    assert_eq!(parser::fmt_num(2.0), "2");
    assert_eq!(parser::fmt_num(-4.0), "-4");
    assert_eq!(parser::fmt_num(2.5), "2.5");
    assert_eq!(parser::fmt_num(0.0), "0");
    assert_eq!(parser::fmt_num(-0.0), "0");
}

// ───────────────────────── 错误信息 ─────────────────────────
#[test]
fn every_code_has_message() {
    for code in 1..=16 {
        let m = parser::message(code);
        assert!(!m.is_empty(), "错误码 {} 没有说明", code);
        assert_ne!(m, "表达式有误", "错误码 {} 落到了兜底文案", code);
    }
}
