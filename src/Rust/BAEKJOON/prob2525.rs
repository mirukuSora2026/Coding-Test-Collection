//! 오븐 시계 - 2525

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let time: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let times = (time[0] * 60 + time[1] + time[2]) % 1440;
    // time[0] * 60 >> 시(h)를 분으로 변경
    // time[1] + time[2] >> 현재 분 + 오븐이 걸리는 분 더하기
    // % 1440 >> 하루는 1440분이므로, 1440으로 나눈 나머지를 가져오면
    //           다음 날로 넘어가게 된다.
    
    print!("{} {}", times / 60, times % 60)

}