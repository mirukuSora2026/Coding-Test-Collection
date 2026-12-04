//! A+B - 8 - 11022

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    for i in 0..iter.next().unwrap().parse::<i32>().unwrap() {
        let a = iter.next().unwrap().parse::<i32>().unwrap();
        let b = iter.next().unwrap().parse::<i32>().unwrap();
        println!("Case #{}: {} + {} = {}", i + 1, a, b, a + b);
    }
}