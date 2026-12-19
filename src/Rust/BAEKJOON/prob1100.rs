//! 하얀 칸 - 1100

use std::io::{Read, self};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut iter = input.split_whitespace();

    let fi = [true, false, true, false, true, false, true, false];
    let se = [false, true, false, true, false, true, false, true];

    let mut now = true;
    let mut cnt = 0;

    for i in iter {
        for j in 0..8 {
            if now {
                if i.chars().nth(j).unwrap() == 'F' &&
                    fi[j] {
                    cnt += 1;
                }
            } else {
                if i.chars().nth(j).unwrap() == 'F' &&
                    se[j] {
                    cnt += 1;
                }
            }
        }
        now = !now;
    }

    print!("{cnt}")
}