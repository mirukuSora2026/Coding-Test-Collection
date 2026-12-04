//! 다이얼 - 5622

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut res = 0;

    for i in inp.trim().chars() {
        let c = match i {
            'A'..='C' => 3,
            'D'..='F' => 4,
            'G'..='I' => 5,
            'J'..='L' => 6,
            'M'..='O' => 7,
            'P'..='S' => 8,
            'T'..='V' => 9,
            'W'..='Z' => 10,
            _ => 0,
        };

        res += c;
    }
    print!("{}", res)
}