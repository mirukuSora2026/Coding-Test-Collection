//! 오븐 시계 - 2525

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut time: Vec<i32> = Vec::new();

    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    time.push(iter.next().unwrap().parse::<i32>().unwrap());
    time.push(iter.next().unwrap().parse::<i32>().unwrap());

    inp.clear();
    io::stdin().read_line(&mut inp).unwrap();
    time.push(inp.trim().parse::<i32>().unwrap());

    let times = (time[0] * 60 + time[1] + time[2]) % 1440;

    print!("{} {}", times / 60, times % 60)

}