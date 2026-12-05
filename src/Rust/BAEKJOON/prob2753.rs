//! 윤년 - 2753
//! 
//! 윤년 구하는 법은 아래와 같다.
//! 
//! 년도 % 4가 0이면서 년도 % 100이 0이거나
//! 년도 % 400이 0이어야한다.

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