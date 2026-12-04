//! 최댓값 - 2562

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let mut res = -1;
    let mut loc = 0;

    for i in 0..iter.len() {
        if iter[i] > res {
            res = iter[i];
            loc = i + 1;
        }
    }

    print!("{}\n{}", res, loc)
}