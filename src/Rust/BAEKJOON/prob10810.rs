//! 공 넣기 - 10810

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
    // 바구니 갯수
    let times = iter.next().unwrap().parse::<i32>().unwrap();
    // 바구니에 공을 넣을 횟수

    let mut bags: Vec<i32> = vec![-1; n as usize];

    for i in 0..times {
        let start = iter.next().unwrap().parse::<i32>().unwrap();
        // 공을 바꿀 바구니의 시작 번호
        let end = iter.next().unwrap().parse::<i32>().unwrap();
        // 공을 바꿀 바구니의 끝 번호
        let tar_val = iter.next().unwrap().parse::<i32>().unwrap();
        // 바꿀 공의 값
        
        for j in start..=end {
            bags[(j - 1) as usize] = tar_val;
        }
    }

    for i in 0..n {
        print!("{} ", if bags[i as usize] == -1 { 0 } else { bags[i as usize] });
        // -1이 기본값이었기 때문에, -1이면 0을 출력하도록 해야한다.
    }
}
