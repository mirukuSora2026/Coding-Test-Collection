//! 괄호 - 9012

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let times: i32 = iter.next().unwrap().parse().unwrap();

    for _ in 0..times {
        let tar = iter.next().unwrap().trim().to_string();
        if tar.chars().nth(0).unwrap() == ')' ||
            tar.chars().nth(tar.len() - 1).unwrap() == '(' {
            println!("NO");
            continue;
        }

        let mut val = 0;
        for j in tar.chars() {
            if j == '(' { val += 1 } else { val -= 1 }
            if val < 0 {
                break;
            }
        }

        println!("{}", if val == 0 { "YES" } else { "NO" })
    }
}