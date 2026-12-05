//! 나머지 - 3052

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let values: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();
    let mut res: Vec<i32> = Vec::new();

    for i in values {
        let val = i % 42;
        if !res.contains(&val) { res.push(val) }
        // contains는 &로 참조해야한다.
    }

    println!("{}", res.len())
}