//! 1998년생인 내가 태국에서는 2541년생?! - 18108

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input: String = String::new();

    io::stdin().read_line(&mut input).unwrap();

    let now: i32 = input.trim().parse::<i32>().unwrap();

    print!("{}", now - 543);
}