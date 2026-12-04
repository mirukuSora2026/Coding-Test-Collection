//! 알파벳 찾기 - 10809

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let str = inp.trim();
    let mut res = vec![-1; 26];
    for i in 0..str.len() {
        let loc = (str.chars().nth(i).unwrap() as usize) - ('a' as usize);
        if res[loc] == -1 { res[loc] = i as i32; }
    }

    for i in 0..26 {
        print!("{} ", res[i])
    }
}