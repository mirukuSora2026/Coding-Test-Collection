//! 중앙 이동 알고리즘 - 2903
//!
//! 초기 정사각형의 한 변에는 2개의 점이 존재한다.
//! 각 단계에서 인정한 점 사이에 새로운 점이 추가되므로,
//! 한 변의 점 사이 간격 수는 매 단계 2배가 된다.
//!
//! 따라서 N단계 이후 한 변의 점 개수는 2^N + 1개이며,
//! 전체 점은 정사각형 격자로 배열되므로, (2^N + 1)^2개이다.

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let steps: u32 = inp.trim().parse().unwrap();
    println!("{}", (2_i32.pow(steps) + 1).pow(2));
    // pow는 구체적인 정수 타입을 정해야한다 : E0689
    // value.pow(x: unsigned int) == value ** x
}
