//! 빠른 A + B - 15552

use std::fmt::Write;
use std::io::{Read, self};

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let mut res = String::new();
    for _ in 0..iter.next().unwrap().parse::<i32>().unwrap() {
        let a = iter.next().unwrap().parse::<i32>().unwrap();
        let b = iter.next().unwrap().parse::<i32>().unwrap();
        writeln!(res, "{}", a + b).unwrap();
    }

    print!("{}", res)
}