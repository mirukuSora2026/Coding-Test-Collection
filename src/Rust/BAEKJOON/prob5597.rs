//! 과제 안 내신 분..? - 5597

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let stds: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    for i in 1..=30 {
        if !stds.contains(&i) { println!("{}", i) }
    }
}