//! 공 넣기 - 10810

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let n = iter.next().unwrap().parse::<i32>().unwrap();
    let times = iter.next().unwrap().parse::<i32>().unwrap();
    let mut bags: Vec<i32> = vec![-1; n as usize];

    for i in 0..times {
        let start = iter.next().unwrap().parse::<i32>().unwrap();
        let end = iter.next().unwrap().parse::<i32>().unwrap();
        let tar_val = iter.next().unwrap().parse::<i32>().unwrap();
        for j in start..=end {
            bags[(j - 1) as usize] = tar_val;
        }
    }

    for i in 0..n {
        print!("{} ", if bags[i as usize] == -1 { 0 } else { bags[i as usize] });
    }
}