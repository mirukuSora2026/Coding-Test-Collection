//! 문자와 문자열 - 27866

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let source = iter.next().unwrap().to_string();

    println!("{}", source.chars().nth(iter
        .next().unwrap().parse::<usize>()
        .unwrap() -1).unwrap());
}