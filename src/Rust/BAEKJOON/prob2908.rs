//! 상수 - 2908

use std::cmp::max;
use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let a: String = iter.next().unwrap().chars().rev().collect();
    let b: String = iter.next().unwrap().chars().rev().collect();
    print!("{}", max(a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap()))
}