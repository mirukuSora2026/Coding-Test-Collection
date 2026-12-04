//! 윤년 - 2753

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();

    let year = input.trim().parse::<i32>().unwrap();

    print!("{}", if year % 4 == 0 && year % 100 != 0 || year % 400 == 0 { 1 } else { 0 })
}