//! 평균 - 1546

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut scores: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let times = scores[0];
    scores.remove(0);
    let max = scores.iter().max().copied().unwrap() as f64;
    // iter()는 &i32를 반환하므로 max()의 결과는 Option<&i32>이다.
    // copied()로 Option<i32>로 변환한 뒤,
    // unwrap()으로 i32를 꺼내야 as f64 형변환이 가능하다.
    // copied()는 역참조(*)와 같다.

    let mut sum = 0.0;

    for i in 0..times {
        let val = scores[i as usize] as f64;
         sum += val / max * 100.0;
    }

    println!("{}", sum / times as f64)
}