use calc4::{hexcvt, parser};

fn main() {
    let cases = [
        "1+2*3", "sqrt(16)+2^10", "sin sin 0.5", "2Pi", "3(4+5)",
        "sin cos 0.5", "lg ln 100", "arctan(1)*4", "-2^2", "exp(1)",
        "round(2.5)", "lg(1000)", "1+2)xyz", "1+2) xyz",
    ];
    for c in cases {
        match parser::eval(c) {
            Ok(v) => println!("{:<18} = {}", format!("[{}]", c), v),
            Err(e) => println!("{:<18} ERR {} {}", format!("[{}]", c), e, parser::message(e)),
        }
    }
    println!("--- hex ---");
    for s in ["DEADBEEF", "0xDEADBEEF", "deadbeef", "FFFFFFFFFFFFFFFF", "0", "0xff"] {
        println!("{:>18} -> DEC {:?}", s, hexcvt::hex_to_dec(s));
    }
    for s in ["3735928559", "0", "18446744073709551615"] {
        match s.parse::<u64>() {
            Ok(v) => println!("{:>18} -> HEX {}", s, hexcvt::dec_to_hex(v, 0)),
            Err(e) => println!("{:>18} parse err {}", s, e),
        }
    }
}
