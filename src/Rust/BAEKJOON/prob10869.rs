//! 사칙연산 - 10869

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input: String = String::new();

    io::stdin().read_line(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let a: i64 = iter.next().unwrap().parse().unwrap();
    let b: i64 = iter.next().unwrap().parse().unwrap();

    print!("{}\n{}\n{}\n{}\n{}",
            a + b,
            a - b,
            a * b,
            a / b,
            a % b
    )
}