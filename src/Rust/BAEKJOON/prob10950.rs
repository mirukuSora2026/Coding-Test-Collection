//! A+B - 3 - 10950

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let vals:Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    for i in 0..vals[0] {
        let idx = if i == 0 { i + 1 } else { i * 2 + 1};
        println!("{}", vals[idx as usize] + vals[(idx + 1) as usize]);
    }
}