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
        // repeat()는 문자열을 여러번 반복하는 메서드이다.
        let stars = stars.repeat(2 * i + 1);
        println!("{}{}", spaces, stars)
    }

    for i in (0..times - 1).rev() {
        // .rev()로 오름차순을 내림차순으로 변경한다.
        let spaces = " ".repeat(times - i - 1);
        let stars = stars.repeat(2 * i + 1);
        println!("{}{}", spaces, stars)
    }
}