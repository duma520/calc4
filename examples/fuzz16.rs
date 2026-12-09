use calc4::parser;

/// 穷举短表达式，统计错误码 16（E_TRAILING）到底能不能被触发。
fn main() {
    let alpha = ['1', '2', '+', '-', '*', '/', '(', ')', ' ', 's', 'i', 'n', 'P'];
    let mut count16 = 0usize;
    let mut total = 0usize;
    let mut samples: Vec<String> = Vec::new();

    fn rec(alpha: &[char], buf: &mut String, depth: usize, max: usize,
           count16: &mut usize, total: &mut usize, samples: &mut Vec<String>) {
        if depth == max {
            return;
        }
        for &c in alpha {
            buf.push(c);
            *total += 1;
            if let Err(e) = parser::eval(buf) {
                if e == 16 {
                    *count16 += 1;
                    if samples.len() < 10 {
                        samples.push(buf.clone());
                    }
                }
            }
            rec(alpha, buf, depth + 1, max, count16, total, samples);
            buf.pop();
        }
    }

    let mut buf = String::new();
    rec(&alpha, &mut buf, 0, 5, &mut count16, &mut total, &mut samples);

    println!("穷举长度 1..5 的表达式，共 {} 条", total);
    println!("触发错误 16 的条数：{}", count16);
    if samples.is_empty() {
        println!("结论：错误 16 在现有实现中不可达（死代码）");
    } else {
        println!("样例：{:?}", samples);
    }
}
