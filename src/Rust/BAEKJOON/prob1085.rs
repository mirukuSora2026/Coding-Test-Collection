//! 직사각형에서 탈출 - 1085

use std::cmp::min;
use std::io;

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut iter = inp.trim().split_whitespace();

    let x = iter.next().unwrap().parse::<i64>().unwrap();
    let y = iter.next().unwrap().parse::<i64>().unwrap();
    let w = iter.next().unwrap().parse::<i64>().unwrap();
    let h = iter.next().unwrap().parse::<i64>().unwrap();

    // 1. 좌우 변 중 더 가까운 거리와 상하 변 중 더 가까운 거리 찾기
    // 2. 두 거리 중 더 작은 값을 반환하기
    let res = min(min(x, y), min(w - x, h - y));
    print!("{}", res)
}