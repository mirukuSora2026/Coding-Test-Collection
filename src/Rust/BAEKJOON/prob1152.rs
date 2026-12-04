//! 단어의 갯수 - 1152

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let res = inp.split_whitespace().count();
    // splitWhiteSpace 자료형에 count 사용 가능


    print!("{}", res)
}
