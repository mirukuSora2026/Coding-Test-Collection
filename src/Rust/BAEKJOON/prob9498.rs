//! 시험 성적 - 9498

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).unwrap();
 
    let score = input.trim().parse::<i32>().unwrap();
    
    if score >= 90 { print!("A") }
    else if score >= 80 { print!("B") }
    else if score >= 70 { print!("C") }
    else if score >= 60 { print!("D") }
    else { print!("F") }
}