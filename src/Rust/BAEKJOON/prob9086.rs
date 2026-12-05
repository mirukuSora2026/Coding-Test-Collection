//! 문자열 - 9086

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let times = iter.next().unwrap().parse::<usize>().unwrap();

    for i in 0..times {
        let str = iter.next().unwrap().to_string();
        if str.len() == 1 { println!("{}{}", str, str) }
        else {
            println!("{}{}", str.chars().nth(0).unwrap(), 
                             str.chars().nth(str.len() - 1).unwrap())
        }
    }
}