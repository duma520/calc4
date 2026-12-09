//! 表达式求值 —— 忠实移植自火山「公式计算类」的 `MathExpressionCalc.cpp`（226 行）。
//!
//! 保留的原行为（这些都是原作者有意设计、或已被长期使用固化的特性）：
//! * 空格 / Tab 忽略；
//! * `Pi` / `pi` 字面量（大小写不敏感，2 字符）；
//! * 13 个函数，**可省略括号叠加**：`arcsin sin 0.5` 等价于 `arcsin(sin(0.5))`；
//! * **隐式乘法**：`2(3)`、`(1+2)(3+4)`、`2sqrt(9)`；
//! * 错误码 1..10 与旧版保持一致。
//!
//! 修正的缺陷（旧版会静默给出错误结果，见 `README.md`「修了什么」）：
//! ① 括号不平衡不再静默通过（多一个 `)` / 少一个 `)` 都报错）；
//! ② 表达式尾部的垃圾字符不再被静默忽略；
//! ③ 除数为零、`sqrt(-1)`、溢出等不再静默输出 `inf` / `nan`；
//! ④ `2^-3`、`2*-3` 这类「运算符后跟一元负号」不再误报「运算符粘连」；
//! ⑤ 嵌套深度加上限，避免恶意输入把栈打爆。

/// 旧版原有错误码（数值不变，便于与旧程序对照）
pub const E_NON_ASCII: i32 = 1;
pub const E_PI_AFTER_RPAREN: i32 = 2;
pub const E_PI_BEFORE_LPAREN: i32 = 3;
pub const E_PI_TWICE: i32 = 4;
pub const E_UNKNOWN_FUNC: i32 = 5;
pub const E_OP_JAM: i32 = 6;
pub const E_POW_TWICE: i32 = 7;
pub const E_NUM_JAM: i32 = 8;
pub const E_INCOMPLETE: i32 = 9;
pub const E_OTHER: i32 = 10;

/// 修正缺陷后新增的错误码（旧版在这些位置会出错值、不会报错）
pub const E_MISSING_RPAREN: i32 = 11;
pub const E_EXTRA_RPAREN: i32 = 12;
pub const E_DIV_ZERO: i32 = 13;
pub const E_DOMAIN: i32 = 14;
pub const E_TOO_DEEP: i32 = 15;
pub const E_TRAILING: i32 = 16;

const PI: f64 = 3.14159265358979323846264338328;
const MAX_DEPTH: u32 = 64;

/// 内部标记：一元负号。ASCII 30 < 32，与函数号同处「函数区」，由 simplify 消费。
const NEG: char = '\u{1e}';

const FUNCS: [&str; 13] = [
    "sin", "cos", "tan", "sqrt", "arcsin", "arccos", "arctan", "lg", "ln", "exp", "ceil",
    "floor", "round",
];

/// 错误码 → 中文说明（给界面直接显示）
pub fn message(code: i32) -> &'static str {
    match code {
        E_NON_ASCII => "非法字符（只接受英文与半角符号）",
        E_PI_AFTER_RPAREN => "Pi 左侧不能紧跟右括号",
        E_PI_BEFORE_LPAREN => "Pi 右侧不能紧跟左括号",
        E_PI_TWICE => "两个 Pi 不能相连",
        E_UNKNOWN_FUNC => "未知的函数名",
        E_OP_JAM => "运算符粘连（如 2--3）",
        E_POW_TWICE => "乘幂符 ^ 不能连用",
        E_NUM_JAM => "两个数字粘连（缺运算符）",
        E_INCOMPLETE => "表达式不完整",
        E_OTHER => "操作数不足（运算符缺一端）",
        E_MISSING_RPAREN => "缺少右括号 )",
        E_EXTRA_RPAREN => "多余的右括号 )",
        E_DIV_ZERO => "除数为零",
        E_DOMAIN => "数学域错误或结果溢出",
        E_TOO_DEEP => "括号嵌套过深",
        E_TRAILING => "表达式尾部有多余内容",
        _ => "表达式有误",
    }
}

fn is_func(id: char) -> bool {
    let n = id as u32;
    (7..=19).contains(&n) || id == NEG
}

fn apply_func(id: char, x: f64) -> f64 {
    match id as u32 {
        7 => x.sin(),
        8 => x.cos(),
        9 => x.tan(),
        10 => x.sqrt(),
        11 => x.asin(),
        12 => x.acos(),
        13 => x.atan(),
        14 => x.log10(),
        15 => x.ln(),
        16 => x.exp(),
        17 => x.ceil(),
        18 => x.floor(),
        19 => x.round(),
        _ => -x, // NEG
    }
}

/// 把压在运算符栈顶的连续函数（及一元负号）依次作用到 x 上。
/// 对应原 `simplify()`：栈顶是最后压入的函数，所以先作用它。
fn simplify(x: f64, op: &mut Vec<char>) -> f64 {
    let mut v = x;
    while let Some(&id) = op.last() {
        if !is_func(id) {
            break;
        }
        v = apply_func(id, v);
        op.pop();
    }
    v
}

fn starts_pi(s: &[char]) -> bool {
    s.len() >= 2 && s[0].eq_ignore_ascii_case(&'P') && s[1].eq_ignore_ascii_case(&'i')
}

fn matches_ci(s: &[char], f: &str) -> bool {
    let fl = f.len();
    if s.len() < fl {
        return false;
    }
    s[..fl]
        .iter()
        .zip(f.chars())
        .all(|(a, b)| a.eq_ignore_ascii_case(&b))
}

/// 解析一个数字前缀，返回 (值, 消费的字符数)。语义对齐 C 的 `_tcstod`。
fn parse_number(s: &[char]) -> Result<(f64, usize), i32> {
    let mut i = 0usize;
    let mut has_digit = false;
    while i < s.len() && s[i].is_ascii_digit() {
        i += 1;
        has_digit = true;
    }
    if i < s.len() && s[i] == '.' {
        i += 1;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
            has_digit = true;
        }
    }
    if !has_digit {
        return Err(E_NON_ASCII);
    }
    // 科学计数法指数部分；不构成合法指数时按原样回退（'e' 交给后面的函数名判定）
    if i < s.len() && (s[i] == 'e' || s[i] == 'E') {
        let save = i;
        let mut j = i + 1;
        if j < s.len() && (s[j] == '+' || s[j] == '-') {
            j += 1;
        }
        if j < s.len() && s[j].is_ascii_digit() {
            while j < s.len() && s[j].is_ascii_digit() {
                j += 1;
            }
            i = j;
        } else {
            i = save;
        }
    }
    let txt: String = s[..i].iter().collect();
    match txt.parse::<f64>() {
        Ok(v) => Ok((v, i)),
        Err(_) => Err(E_NON_ASCII),
    }
}

/// 二元运算统一入口（顺带做了除零判别 —— 修正③）
fn binop(cc: char, a: f64, b: f64) -> Result<f64, i32> {
    Ok(match cc {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => {
            if b == 0.0 {
                return Err(E_DIV_ZERO);
            }
            a / b
        }
        '%' => {
            if b == 0.0 {
                return Err(E_DIV_ZERO);
            }
            a % b
        }
        '^' => a.powf(b),
        _ => a,
    })
}

fn calc(s: &[char], pos: &mut usize, depth: u32) -> Result<f64, i32> {
    if depth > MAX_DEPTH {
        return Err(E_TOO_DEEP);
    }
    let mut stt: Vec<f64> = vec![0.0];
    let mut op: Vec<char> = vec!['+'];
    let mut p = *pos;
    let mut closed = false;

    // 原 do-while：先把从当前位置到串尾整段扫一遍，非 ASCII 直接判非法
    for &c in &s[p..] {
        if c as u32 > 126 {
            return Err(E_NON_ASCII);
        }
    }

    // 表达式开头的正负号直接改写栈底运算符（原样保留）
    if p < s.len() && (s[p] == '-' || s[p] == '+') {
        op[0] = s[p];
        p += 1;
    }

    let mut last = 0u8; // 0 = 期待操作数，1 = 刚拿到操作数

    while p < s.len() {
        let c = s[p];
        if c == ' ' || c == '\t' {
            p += 1;
            continue;
        }

        if c == '(' {
            p += 1;
            let v = calc(s, &mut p, depth + 1)?;
            stt.push(v);
            let n = stt.len();
            stt[n - 1] = simplify(stt[n - 1], &mut op);
            last = 1;
            let next = s.get(p).copied().unwrap_or('\0');
            // 右括号右侧紧跟左括号或函数名 → 视为隐式乘法
            if next == '(' || (next.is_ascii_alphabetic() && !starts_pi(&s[p..])) {
                last = 0;
                let top = *op.last().unwrap();
                if top == '+' || top == '-' {
                    op.push('*');
                } else {
                    if stt.len() < 2 {
                        return Err(E_OTHER);
                    }
                    let n = stt.len();
                    stt[n - 2] *= stt[n - 1];
                    stt.pop();
                }
            }
        } else if c == ')' {
            if depth == 0 {
                return Err(E_EXTRA_RPAREN); // 修正①
            }
            p += 1;
            closed = true;
            break;
        } else if c.is_ascii_alphabetic() {
            if starts_pi(&s[p..]) {
                if last == 1 {
                    return Err(E_PI_AFTER_RPAREN);
                }
                stt.push(PI);
                let n = stt.len();
                stt[n - 1] = simplify(stt[n - 1], &mut op);
                p += 2;
                last = 1;
                let next = s.get(p).copied().unwrap_or('\0');
                if next == '(' {
                    return Err(E_PI_BEFORE_LPAREN);
                }
                if starts_pi(&s[p..]) {
                    return Err(E_PI_TWICE);
                }
            } else {
                let mut hit: Option<(usize, usize)> = None;
                for (i, f) in FUNCS.iter().enumerate() {
                    if matches_ci(&s[p..], f) {
                        hit = Some((i, f.len()));
                        break;
                    }
                }
                match hit {
                    Some((i, len)) => {
                        op.push((7 + i) as u8 as char);
                        p += len;
                    }
                    None => return Err(E_UNKNOWN_FUNC),
                }
            }
        } else if matches!(c, '+' | '-' | '*' | '/' | '%' | '^') {
            // 修正④：期待操作数时出现正负号 → 一元符号，不报粘连。
            // 但若此刻运算符栈顶压着「待作用的函数」（如 `sin+1`），这仍然是无意义输入，
            // 沿用旧版行为报 6，不能悄悄算成 sin(+1)。
            if (c == '-' || c == '+') && last == 0 {
                if op.last().map(|&t| is_func(t)).unwrap_or(false) {
                    return Err(E_OP_JAM);
                }
                if c == '-' {
                    op.push(NEG);
                }
                p += 1;
                continue;
            }
            if last != 1 {
                return Err(E_OP_JAM);
            }
            p += 1;
            if c == '+' || c == '-' {
                // 低的两个优先级：把栈里剩下的运算符全部结算掉
                let mut i = op.len();
                while i > 0 {
                    let cc = *op.last().unwrap();
                    if cc == NEG {
                        let n = stt.len();
                        stt[n - 1] = -stt[n - 1];
                        op.pop();
                    } else {
                        if stt.len() < 2 {
                            return Err(E_OTHER);
                        }
                        let n = stt.len();
                        let b = stt[n - 1];
                        let v = binop(cc, stt[n - 2], b)?;
                        stt[n - 2] = v;
                        op.pop();
                        stt.pop();
                    }
                    i -= 1;
                }
                op.push(c);
            } else if c == '*' || c == '/' || c == '%' {
                let cc = *op.last().unwrap();
                if cc == '+' || cc == '-' {
                    op.push(c);
                } else {
                    *op.last_mut().unwrap() = c;
                    if stt.len() < 2 {
                        return Err(E_OTHER);
                    }
                    let n = stt.len();
                    let b = stt[n - 1];
                    let v = binop(cc, stt[n - 2], b)?;
                    stt[n - 2] = v;
                    stt.pop();
                }
            } else {
                // '^'
                if *op.last().unwrap() == '^' {
                    return Err(E_POW_TWICE);
                }
                op.push(c);
            }
            last = 0;
        } else {
            // 数字
            if last == 1 {
                return Err(E_NUM_JAM);
            }
            let (v, used) = parse_number(&s[p..])?;
            stt.push(v);
            let n = stt.len();
            stt[n - 1] = simplify(stt[n - 1], &mut op);
            p += used;
            if p < s.len() && (s[p] == ' ' || s[p] == '\t') {
                p += 1;
            }
            last = 1;
            let next = s.get(p).copied().unwrap_or('\0');
            if next == '(' || next.is_ascii_alphabetic() {
                last = 0;
                let top = *op.last().unwrap();
                if top == '+' || top == '-' {
                    op.push('*');
                } else {
                    if stt.len() < 2 {
                        return Err(E_OTHER);
                    }
                    let n = stt.len();
                    stt[n - 2] *= stt[n - 1];
                    stt.pop();
                }
            }
        }
    }

    if depth > 0 && !closed {
        return Err(E_MISSING_RPAREN); // 修正①
    }

    let c = s.get(p).copied().unwrap_or('\0');
    if c == ' ' || c == '\t' {
        p += 1;
    }
    *pos = p;

    if op.len() > stt.len() {
        return Err(E_INCOMPLETE);
    }
    let mut i = op.len();
    while i > 0 {
        let cc = *op.last().unwrap();
        if cc == NEG {
            let n = stt.len();
            stt[n - 1] = -stt[n - 1];
            op.pop();
        } else {
            if stt.len() < 2 {
                return Err(E_OTHER);
            }
            let n = stt.len();
            let b = stt[n - 1];
            let v = binop(cc, stt[n - 2], b)?;
            stt[n - 2] = v;
            op.pop();
            stt.pop();
        }
        i -= 1;
    }

    Ok(stt[0])
}

/// 对外入口：求值整条表达式。
pub fn eval(expr: &str) -> Result<f64, i32> {
    let chars: Vec<char> = expr.chars().collect();
    let mut pos = 0usize;
    let v = calc(&chars, &mut pos, 0)?;
    // 修正②：顶层必须把整串吃干净（只允许尾部空白）
    let mut q = pos;
    while q < chars.len() && (chars[q] == ' ' || chars[q] == '\t') {
        q += 1;
    }
    if q < chars.len() {
        return Err(E_TRAILING);
    }
    // 修正③：非有限值（inf / nan）一律按域错误处理，不显示 "inf"
    if !v.is_finite() {
        return Err(E_DOMAIN);
    }
    Ok(v)
}

/// 结果转文本：整数不带小数点，其余用最短可逆表示。
pub fn fmt_num(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    if v.fract() == 0.0 && v.abs() < 1e16 {
        return format!("{}", v as i64);
    }
    format!("{}", v)
}
