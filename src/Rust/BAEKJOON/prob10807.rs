//! 개수 세기 - 10807
//!
//! 문제에서 첫 줄에는 몇 번 반복할 것인지,
//! 둘 쨋 줄에는 숫자들이,
//! 셋 쨋 줄에는 찾아야하는 수가 있다.

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut vec: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        // map과 람다를 이용하여 s를 i32로 다 바꾼다.
        .collect();
        // collect()를 이용하여 Vec<i32>에 저장한다.
    
    let times = vec[0];
    vec.remove(0);
    // 반복할 횟수를 가져온 뒤 첫번째 인덱스의 값을 삭제한다.
    
    let target = vec[vec.len() - 1];
    vec.pop();
    // 찾아야할 수를 가져온 후, 맨 뒤를 .pop()을 이용하여 지운다.
    
    let mut cnt = 0;
    
    for i in vec {
        if i == target { cnt += 1; }
    }
    
    print!("{}", cnt);
}
