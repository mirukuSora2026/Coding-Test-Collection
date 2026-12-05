//! 소트인사이드 - 1427

use std::io;

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut res: Vec<char> = inp.trim().chars().collect();

    res.sort();
    res.reverse();

    print!("{}", res.iter().collect::<String>())
}