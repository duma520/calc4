//! 差分验证：读取 C++ 原实现产出的 `表达式 \t rc \t 值` 清单，
//! 用 Rust 实现逐行比对错误码与数值，打印不一致项。
//!
//! 用法（在 calc4 目录下）：
//!   cargo run --release --example diffcheck -- ../cpp_out.txt

use calc4::parser;
use std::io::{BufRead, BufReader};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "cpp_out.txt".to_string());
    let f = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("打不开 {}: {}", path, e);
            std::process::exit(2);
        }
    };

    let mut total = 0usize;
    let mut same = 0usize;
    let mut rc_diff = 0usize;
    let mut val_diff = 0usize;
    let mut shown = 0usize;

    for line in BufReader::new(f).lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        let mut it = line.split('\t');
        let expr = match it.next() {
            Some(s) => s,
            None => continue,
        };
        let cpp_rc: i32 = match it.next().and_then(|s| s.parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let cpp_val: f64 = match it.next().and_then(|s| s.parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        total += 1;

        match parser::eval(expr) {
            Ok(v) => {
                if cpp_rc != 0 {
                    rc_diff += 1;
                    if shown < 25 {
                        println!(
                            "[RC] {:<20} C++ rc={} | Rust OK = {}",
                            format!("[{}]", expr),
                            cpp_rc,
                            v
                        );
                        shown += 1;
                    }
                } else {
                    // 两边都成功：比较数值（NaN 与 inf 已由 Rust 侧拦成错误）
                    let eq = if cpp_val == 0.0 && v == 0.0 {
                        true
                    } else {
                        (cpp_val - v).abs() <= 1e-9 * cpp_val.abs().max(1.0)
                    };
                    if eq {
                        same += 1;
                    } else {
                        val_diff += 1;
                        if shown < 25 {
                            println!(
                                "[VAL] {:<20} C++ = {} | Rust = {}",
                                format!("[{}]", expr),
                                cpp_val,
                                v
                            );
                            shown += 1;
                        }
                    }
                }
            }
            Err(e) => {
                if cpp_rc == 0 {
                    rc_diff += 1;
                    if shown < 25 {
                        println!(
                            "[RC] {:<20} C++ OK = {} | Rust rc={} ({})",
                            format!("[{}]", expr),
                            cpp_val,
                            e,
                            parser::message(e)
                        );
                        shown += 1;
                    }
                } else if cpp_rc == e {
                    same += 1;
                } else {
                    rc_diff += 1;
                    if shown < 25 {
                        println!(
                            "[RC] {:<20} C++ rc={} | Rust rc={}",
                            format!("[{}]", expr),
                            cpp_rc,
                            e
                        );
                        shown += 1;
                    }
                }
            }
        }
    }

    println!("─────────────────────────────────────");
    println!("总用例     : {}", total);
    println!("完全一致   : {}", same);
    println!("错误码不同 : {}", rc_diff);
    println!("数值不同   : {}", val_diff);
    if rc_diff + val_diff == 0 {
        println!("结论       : Rust 实现与原 C++ 完全等价");
    } else {
        println!("结论       : 存在差异，见上方明细");
    }
}
