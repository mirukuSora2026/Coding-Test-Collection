//! X보다 작은 수 - 10871

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut vec: Vec<i32> = inp.split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect();

    vec.remove(0);
    let target = vec[0];
    vec.remove(0);

    let mut res: Vec<String> = Vec::new();

    for i in vec {
        if target > i {
            res.push(i.to_string());
        }
    }

    println!("{}", res.join(" "));
}