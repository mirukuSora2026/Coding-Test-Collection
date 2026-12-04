//! 문자열 반복 - 2675

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let times = iter.next().unwrap().parse::<i32>().unwrap();

    for i in 0..times {
        let rep = iter.next().unwrap().parse::<i32>().unwrap();
        let str = iter.next().unwrap().to_string();

        for i in 0..str.len() {
            for _ in 0..rep {
                print!("{}", str.chars().nth(i).unwrap())
            }
        }
        println!()
    }
}