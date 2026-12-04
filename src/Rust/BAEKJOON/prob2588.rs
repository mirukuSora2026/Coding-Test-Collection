//! 곱셈 - 2588

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let target: i32 = iter.next().unwrap().parse().unwrap();
    let target1: i32 = iter.next().unwrap().parse().unwrap();
    let val: Vec<char> = target1.to_string().chars().collect();
    let mut vals:Vec<i32> = Vec::new();

    for i in 0..3 { vals.push(val[i].to_digit(10).unwrap() as i32); }

    println!("{}", target * vals[2]);
    println!("{}", target * vals[1]);
    println!("{}", target * vals[0]);
    println!("{}", target * target1);
}