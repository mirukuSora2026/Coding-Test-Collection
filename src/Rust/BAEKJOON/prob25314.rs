//! 코딩은 체육과목 입니다 - 25314

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let bytes = inp.trim().parse::<i32>().unwrap();
    let mut res = String::new();

    for i in 0..bytes / 4 {
        res += "long "
    }

    print!("{}int", res)
}