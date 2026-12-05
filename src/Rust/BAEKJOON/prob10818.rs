//! 최소, 최대 - 10818

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let val: Vec<i32> = inp.split_whitespace()
        .map(|v| v.parse::<i32>().unwrap())
        .collect();

    println!("{} {}", val[1..].iter().min().unwrap(),
             val[1..].iter().max().unwrap());
    // 입력 받은 값에서 0번째 값은 필요가 없기 때문에,
    // val[1..]으로 1번째 값부터 다 꺼내온다.
}