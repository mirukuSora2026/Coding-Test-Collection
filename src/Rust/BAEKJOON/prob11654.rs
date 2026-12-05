//! 아스키 코드 - 11654

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    println!("{}", inp.trim().parse::<char>().unwrap() as u8)
    // char을 uint 또는 usize로 변환 시, 아스키코드가 된다.
}