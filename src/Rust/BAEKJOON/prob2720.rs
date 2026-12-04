//! 세탁소 사장 동혁 - 2720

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