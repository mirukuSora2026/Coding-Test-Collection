//! 최댓값 - 2566

use std::io;
use std::io::Read;

pub fn test() {
    main()
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let grid: Vec<Vec<i32>> = inp.lines()
        // lines()를 이용하여 줄 별로 나눈다. (\n으로 구분)
        .map(|v1|
            v1.split_whitespace()
                .map(|v2| v2.parse::<i32>().unwrap())
                .collect())
        .collect();

    let max_val = grid.iter().flatten().max().copied().unwrap();
    // flatten()을 이용하면 2차원을 1차원으로 펼쳐준다.
    let mut res: Vec<usize> = Vec::new();

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if max_val == grid[i][j] {
                res.push(i + 1);
                res.push(j + 1);
            }
        }
    }

    print!("{}\n{} {}", max_val, res[0], res[1])
}