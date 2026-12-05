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
    
    iter.next();
    // 값을 저장하지않고, 순회 위치만 옮겨준다.
    
    let nums = iter.next().unwrap().
        parse::<String>().unwrap();
    
    let mut res = 0;

    for i in nums.chars() {
        res += i.to_digit(10).unwrap();
    }

    println!("{}", res)
}