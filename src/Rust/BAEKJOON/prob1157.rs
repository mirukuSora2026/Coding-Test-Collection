//! 단어 공부 - 1157

use std::io;
use std::collections::HashMap;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut res: HashMap<String, i32> = HashMap::new();

    for i in inp.trim().chars() {
        *res.entry(i.to_string().to_uppercase()).or_insert(0) += 1;
    }

    let mut ans = "?";
    let max_val = res.values().max().unwrap();
    let mut fnd = 0;

    for (k, v) in &res {
        if v == max_val {
            ans = k;
            fnd += 1;
        }
    }

    if fnd > 1 { print!("?") }
    else { println!("{}", ans) }
}