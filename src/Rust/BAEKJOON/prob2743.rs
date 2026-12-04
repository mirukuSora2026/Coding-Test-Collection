//! 단어 길이 재기 - 2743

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();

    println!("{}", inp.trim().len())
}