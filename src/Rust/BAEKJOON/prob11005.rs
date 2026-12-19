//! 진법 변환 2 - 11005

use std::io;

fn to_base(num: i64, base: u32) -> Vec<String> {
    let mut n = num;
    let mut res: Vec<String> = Vec::new();

    while n > 0 {
        let remainder = n % base as i64;
        n /= base as i64;
        res.push(remainder.to_string());
    }

    for i in 0..res.len() {
        res[i] = char::from_digit(res[i].parse::<u32>().unwrap(), base)
            .unwrap().to_ascii_uppercase().to_string();
    }

    res
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let n: i64 = iter.next().unwrap().parse().unwrap();
    let b: u32 = iter.next().unwrap().parse().unwrap();

    let res = to_base(n, b).iter().rev()
        .map(|x| x.to_string()).collect::<Vec<String>>();

    print!("{}", res.join(""))
}