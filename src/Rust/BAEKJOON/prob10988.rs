//! 팰린드롬인지 확인하기 - 10988

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let chars: Vec<char> = inp.trim().chars().collect();

    if chars.len() % 2 != 0 {
        let mut left: i32 = (chars.len() / 2) as i32;
        let mut right: i32 = (chars.len() / 2) as i32;

        while left >= 0 && right < chars.len() as i32 {
            if chars[left as usize] != chars[right as usize] {
                print!("0");
                return;
            }

            left -= 1;
            right += 1;
        }
    } else {
        let mut left: i32 = (chars.len() / 2) as i32 - 1;
        let mut right: i32 = (chars.len() / 2) as i32;

        while left >= 0 && right < chars.len() as i32 {
            if chars[left as usize] != chars[right as usize] {
                print!("0");
                return;
            }

            left -= 1;
            right += 1;
        }
    }

    print!("{}", 1)
}