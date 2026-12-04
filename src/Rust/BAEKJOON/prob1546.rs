//! 평균 - 1546

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut scores: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let times = scores[0];
    scores.remove(0);
    let max = scores.iter().max().copied().unwrap() as f64;
    let mut sum = 0.0;

    for i in 0..times {
        let val = scores[i as usize] as f64;
         sum += val / max * 100.0;
    }

    println!("{}", sum / times as f64)
}