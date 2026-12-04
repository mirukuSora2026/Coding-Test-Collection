//! 바구니 뒤집기 - 10811

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut li = inp.split_whitespace();

    let n = li.next().unwrap().parse::<i32>().unwrap();
    let m = li.next().unwrap().parse::<i32>().unwrap();
    let mut res: Vec<i32> = (1..=n).collect();

    for i in 0..m {
        let a = li.next().unwrap().parse::<usize>().unwrap();
        let b = li.next().unwrap().parse::<usize>().unwrap();
        res[(a - 1)..b].reverse();
    }

    for i in res { print!("{} ", i) }
}