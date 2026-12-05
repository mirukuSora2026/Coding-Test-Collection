//! 바구니 뒤집기 - 10811

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut li = inp.split_whitespace();

    let n = li.next().unwrap().parse::<i32>().unwrap();
    let m = li.next().unwrap().parse::<i32>().unwrap();
    let mut res: Vec<i32> = (1..=n).collect();
    // 1..=n을 collect()하면 1~n까지의 값이 Vec에 저장된다.

    for i in 0..m {
        let a = li.next().unwrap().parse::<usize>().unwrap();
        let b = li.next().unwrap().parse::<usize>().unwrap();
        res[(a - 1)..b].reverse();
        // res[]하고 [] 안에 범위 표현식을 넣고 reverse를 하면
        // res[a-1] ~ [b] 사이를 뒤집을 수 있다.
    }

    for i in res { print!("{} ", i) }
}