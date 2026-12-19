//! 행렬 덧셈 - 2738

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();

    let mut iter = inp.split_whitespace();

    let row: usize = iter.next().unwrap().parse().unwrap();
    let col: usize = iter.next().unwrap().parse().unwrap();

    let mut matrix: Vec<Vec<i32>> = Vec::new();

    for _ in 0..row * 2 {
        let mut line = Vec::new();

        for _ in 0..col {
            let value: i32 = iter.next().unwrap().parse().unwrap();
            line.push(value);
        }

        matrix.push(line);
    }

    for i in 0..row {
        for j in 0..col {
            matrix[i][j] += matrix[i + row][j];
        }
    }

    for i in 0..row {
        for j in 0..col {
            print!("{} ", matrix[i][j]);
        }
        println!();
    }
}
