//! 약수 구하기 - 2501

use std::io;
use std::io::Read;

pub fn test() {
    main()
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let n: i32 = iter.next().unwrap().parse().unwrap();
    let k: usize = iter.next().unwrap().parse().unwrap();
    let mut n1: Vec<i32> = Vec::new();

    for i in 1..=n {
        if n % i == 0 { n1.push(i) }
    }

    print!("{}", n1.get(k - 1).copied().unwrap_or(0))
    // unwrap_or(<값>)을 이용해서 없을 시 대신 가져올 값을 정해놓는다.
    //
    // n1을 인덱싱하는 거와 .get()의 차이점
    // 인덱싱 : 인덱싱으로 가져오려는 대상이 없으면 오류 발생
    // .get() : 가져오려는 대상이 없으면 Option을 반환
    // 확실하게 있으면 인덱싱을 쓰는 게 좋다.
}