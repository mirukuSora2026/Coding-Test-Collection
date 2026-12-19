//! 색종이 - 2563

use std::io::{self, Read};

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let times: i32 = iter.next().unwrap().parse().unwrap();
    let mut matrix: Vec<Vec<bool>> = vec![vec![false; 100]; 100];

    for _ in 0..times {
        let a = iter.next().unwrap().parse::<usize>().unwrap();
        let b = iter.next().unwrap().parse::<usize>().unwrap();

        for i in a..a + 10 {
            for j in b..b + 10 {
                matrix[i][j] = true;
            }
        }
    }

    let mut cnt = 0;
    for i in matrix.iter().flatten().copied() {
        if i == true { cnt += 1 }
    }

    print!("{}", cnt)
}