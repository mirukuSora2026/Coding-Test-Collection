//! 세로읽기 - 10798

use std::io::{Read, self};

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let vecs: Vec<String> = inp.split_whitespace()
        .map(|s| s.to_string())
        .collect::<Vec<String>>();
    let max_len = vecs.iter()
        .map(|s| s.len())
        .max().unwrap();

    for i in 0..max_len {
        for j in 0..5usize {
            if let Some(c) = vecs[j].chars().nth(i) {
                print!("{}", c)
            }
        }


    }
}