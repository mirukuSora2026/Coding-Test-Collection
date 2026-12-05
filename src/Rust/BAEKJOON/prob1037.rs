//! 약수 - 1037
//!
//! N이라는 값이 있을 때,
//! N은 들어오는 값들의 진짜 약수이다. (대신 진짜 약수들에서 1은 빠진다)
//! N을 구하면 된다.
//!
//! max와 min을 구하여 서로를 곱하면 끝이다.
//! 2 4 8이 들어오면 max와 min은 2, 8이고,
//! 2, 4, 8은 16의 약수들이다.

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut vecs: Vec<i32> = inp.split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect();
    vecs.remove(0);

    print!("{}", vecs.iter().max().unwrap() * vecs.iter().min().unwrap());
}

pub fn test() {
    main()
}
