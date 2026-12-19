//! - 나누기 - 1075
//!
//! 완전 탐색을 이용하여 푼다.

use std::io;
use std::io::Read;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut iter = input.split_whitespace();

    let n = iter.next().unwrap().parse::<i32>().unwrap();
    let f = iter.next().unwrap().parse::<i32>().unwrap();
    // 기준값 만들기
    // ex. 1274 -> 12 -> 1200
    // 위를 아래의 식이 만들어줌
    let n1 = (n / 100) * 100;

    for i in 0..100 {
        if (n1 + i) % f == 0 {
            // 마지막 2자리만 출력
            print!("{:02}", i);
            break;
        }
    }
}