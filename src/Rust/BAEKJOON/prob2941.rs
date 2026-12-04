//! 크로아티아 알파벳 - 2941

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let croatia = ["c=", "c-", "dz=", "d-", "lj", "nj", "s=", "z="];

    for i in croatia {
        inp = inp.replace(i, "#");
    }

    print!("{}", inp.trim().len())
}