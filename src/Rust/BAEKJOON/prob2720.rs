//! 세탁소 사장 동혁 - 2720
//!
//! 동전에 4개의 종류가 있다 (0.25, 0.1, 0.05, 0.01).
//! 그러므로 4개의 종류를 내림차순으로 나눗셈해서 몫과 나머지를 구하면 쉽다.

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let times: usize = iter.next().unwrap().parse().unwrap();
    let cents = [25, 10, 5, 1];
    let mut res: Vec<Vec<i32>> = vec![vec![0; 4]; times];

    for i in 0..times {
        let mut cent: i32 = iter.next().unwrap().parse().unwrap();

        for j in 0..4 {
            res[i][j] = cent / cents[j];
            cent %= cents[j];
        }
    }

    for i in res {
        for j in i {
            print!("{} ", j)
        }
        println!()
    }
}