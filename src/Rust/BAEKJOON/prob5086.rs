//! 배수와 약수 - 5086

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let vals: Vec<i32> = inp.split_whitespace()
        .map(|v| v.parse::<i32>().unwrap())
        .collect();

    for i in vals.chunks_exact(2) {
        if i[0] == 0 && i[1] == 0 { break; }

        if i[0] > i[1] && i[0] % i[1] == 0 {
            println!("multiple")
        } else if i[0] < i[1] && i[1] % i[0] == 0 {
            println!("factor")
        } else {
            println!("neither")
        }
    }
}