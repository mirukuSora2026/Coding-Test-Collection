//! 진법 변환 - 2745

use std::io;

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let b = iter.next().unwrap().to_string();
    let n = iter.next().unwrap().parse::<u32>().unwrap();

    let res: i64 = i64::from_str_radix(&b, n).unwrap();
    println!("{}", res);
}