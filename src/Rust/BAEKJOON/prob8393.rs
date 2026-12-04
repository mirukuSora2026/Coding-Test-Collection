//! 합 - 8393

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let n = inp.trim().parse::<i32>().unwrap();
    let mut res = 0;

    for i in 1..=n { res += i }

    print!("{}", res)
}