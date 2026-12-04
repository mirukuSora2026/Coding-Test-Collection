//! 주사위 세개 - 2480

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let dices:Vec<i32> = inp.split_whitespace()
        .map(|i| i.parse::<i32>().unwrap())
        .collect();

    if dices[0] == dices[1] && dices [0] == dices[2] && dices[1] == dices[2] {
        print!("{}", 10_000 + dices[0] * 1_000)
    } else if dices[0] == dices[1] || dices [0] == dices[2] || dices[1] == dices[2] {
        if dices[0] == dices[1] { print!("{}", 1_000 + dices[0] * 100) }
        else if dices[0] == dices[2] { print!("{}", 1_000 + dices[0] * 100) }
        else { print!("{}", 1_000 + dices[1] * 100) }
    } else {
        print!("{}", dices.iter().max().unwrap() * 100);
    }
}