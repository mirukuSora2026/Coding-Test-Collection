//! A / B - 1008

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input: String = String::new();

    io::stdin().read_line(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    print!("{}", (iter.next().unwrap().parse::<f64>().unwrap() /
        iter.next().unwrap().parse::<f64>().unwrap()));
}