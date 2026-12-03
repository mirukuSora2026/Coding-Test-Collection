//! 단어의 갯수 - 1152

use std::io;

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let res = inp.split_whitespace().count();


    print!("{}", res)
}
