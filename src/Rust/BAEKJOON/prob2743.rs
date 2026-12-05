//! 단어 길이 재기 - 2743

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();

    println!("{}", inp.trim().len())
    // trim() 없으면 끝에 안보이는 문자까지 인식해버린다.
}