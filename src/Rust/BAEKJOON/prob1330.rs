//! 두 수 비교하기 - 1330

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let a: i64 = iter.next().unwrap().parse().unwrap();
    let b: i64 = iter.next().unwrap().parse().unwrap();

    if a > b { print!(">") }
    else if a < b { print!("<") }
    else { print!("==") }
}