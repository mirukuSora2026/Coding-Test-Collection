//! 공 바꾸기 - 10813

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let n = iter.next().unwrap().parse::<i32>().unwrap();
    let times = iter.next().unwrap().parse::<i32>().unwrap();

    let mut res: Vec<i32> = Vec::new();

    for i in 1..=n {
        res.push(i);
    }

    for i in 0..times {
        let a: i32 = (iter.next().unwrap().parse::<i32>().unwrap() - 1);
        let b: i32 = (iter.next().unwrap().parse::<i32>().unwrap() - 1);
        res.swap(a as usize, b as usize);
        // swap(인덱스 위치1, 인덱스 위치2)를 하면,
        // 서로의 값을 바꿀 수 있다.
    }

    for i in 0..n {
        print!("{} ", res[i as usize])
    }
}