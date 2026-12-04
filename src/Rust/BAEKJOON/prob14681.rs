//! 사분면 고르기 - 14681

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut loc:Vec<i32> = Vec::new();

    for i in 0..2 {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        loc.push(input.trim().parse::<i32>().unwrap());
    }

    if loc[0] > 0 && loc[1] > 0 { print!("{}", 1) }
    else if loc[0] > 0 && loc[1] < 0 { print!("{}", 4) }
    else if loc[0] < 0 && loc[1] < 0 { print!("{}", 3) }
    else { print!("{}", 2) }
}