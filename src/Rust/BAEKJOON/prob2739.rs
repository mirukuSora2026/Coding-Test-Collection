//! 구구단 - 2739

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();

    let i = inp.trim().parse::<i32>().unwrap();

    for j in 1..10 {
        println!("{} * {} = {}", i, j, i * j);
    }
}