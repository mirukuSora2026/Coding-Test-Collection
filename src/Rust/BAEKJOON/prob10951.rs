//! A+B - 4 - 10951

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let value:Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    for p in value.chunks(2) {
        // .chunks(n: usize)는 Vec에서 n개씩 묶는 메서드이다.
        // 1 2 3이 있을 때, [1, 2], [3]으로 묶는다.
        //
        // .chunks_exact(n: usize)를 사용하면
        // 1 2 3이 있을 때, [1, 2]만 되고 나머진 버리게 된다.
        //
        // 추가적으로 .windows(n: usize)를 사용하면
        // 1 2 3이 있을 때, [1, 2], [2, 3]이 된다.
        //
        // 리스트로 반환되기 때문에, [<int>]로 접근이 가능하다.
        println!("{}", p[0] + p[1]);
    }
}