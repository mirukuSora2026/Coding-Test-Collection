//! 킹, 퀸, 룩, 비숍, 나이트, 폰 - 3003

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let vecs: Vec<i32> = inp.trim().split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();
    let defs = vec![1, 1, 2, 2, 2, 8];
    let mut res = vec![0; 6];

    for i in 0..6 {
        res[i] = defs[i] - vecs[i];
    }

    for i in res { print!("{} ", i) }
}