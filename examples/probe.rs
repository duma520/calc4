use calc4::parser;

fn main() {
    let cases = [
        "1..2", "1+", "+*3", "sqrt", "2^3^2", "1 2", "", "(((", "(", ")", "()",
        "sin", "sin+1", "sin()", "asin(2)", "1+中文", "一", "1+２", "Pi2", "Pi(",
        "PiPi", "abc", "2*-3", "2--3", "2+-3", "2^-1", "(1+2", "1+2)", "1+2)xyz",
        "1/0", "0/0", "5%0", "sqrt(-1)", "ln(0)", "2^3599",
    ];
    for c in cases {
        match parser::eval(c) {
            Ok(v) => println!("{:<10} OK  = {}", format!("[{}]", c), v),
            Err(e) => println!("{:<10} ERR = {:>2}  {}", format!("[{}]", c), e, parser::message(e)),
        }
    }
    println!("--- messages ---");
    for code in 1..=16 {
        println!("{:>2}: {}", code, parser::message(code));
    }
}
