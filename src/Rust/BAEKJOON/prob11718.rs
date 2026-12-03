//! 그대로 출력하기 - 11718

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();

    print!("{}", inp)
}