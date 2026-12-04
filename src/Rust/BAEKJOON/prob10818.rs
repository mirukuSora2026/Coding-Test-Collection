//! 최소, 최대 - 10818

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut val: Vec<i32> = inp.split_whitespace()
        .map(|v| v.parse::<i32>().unwrap())
        .collect();

    println!("{} {}", val[1..].iter().min().unwrap(), val[1..].iter().max().unwrap());
}