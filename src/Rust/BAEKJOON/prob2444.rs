//! 별 찍기 - 7 - 2444

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let times = inp.trim().parse::<usize>().unwrap();
    let stars = "*";

    for i in 0..times {
        let spaces = " ".repeat(times - i - 1);
        let stars = stars.repeat(2 * i + 1);
        println!("{}{}", spaces, stars)
    }

    for i in (0..times - 1).rev() {
        let spaces = " ".repeat(times - i - 1);
        let stars = stars.repeat(2 * i + 1);
        println!("{}{}", spaces, stars)
    }
}