//! 숫자의 합 - 11720

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let cnt = iter.next().unwrap().parse::<usize>().unwrap();
    let nums = iter.next().unwrap().parse::<String>().unwrap();
    let mut res = 0;
    for i in 0..cnt {
        res += nums.chars().nth(i).unwrap().to_digit(10).unwrap();
    }

    println!("{}", res)
}