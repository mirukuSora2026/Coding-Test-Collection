//! 아스키 코드 - 11654

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    println!("{}", inp.trim().parse::<char>().unwrap() as u8)
}