//! 개수 세기 - 10807

use std::io;
use std::io::Read;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut vec: Vec<i32> = inp.split_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();
    
    let times = vec[0];
    vec.remove(0);
    
    let target = vec[vec.len() - 1];
    vec.pop();
    
    let mut cnt = 0;
    
    for i in vec {
        if i == target { cnt += 1; }
    }
    
    print!("{}", cnt);
}