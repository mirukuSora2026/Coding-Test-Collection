//! 영수증 - 25304

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut vals = inp.split_whitespace();

    let set_total = vals.next().unwrap().parse::<i64>().unwrap();
    let mut total: i64 = 0;

    for i in 0..vals.next().unwrap().parse::<i32>().unwrap() {
        let pri: i64 = vals.next().unwrap().parse::<i64>().unwrap();
        let cnt: i64 = vals.next().unwrap().parse::<i64>().unwrap();
        total += pri * cnt;
    }
    
    print!("{}", if total == set_total { "Yes" } else { "No" } );
}