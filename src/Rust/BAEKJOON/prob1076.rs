//! 저항 - 1076

use std::io::{self, Read};
use std::collections::HashMap;

fn main() {
    let mut inp = String::new();
    let mut table: HashMap<&str, Vec<i64>> = HashMap::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    
    table.insert("black", vec![0, 1]);
    table.insert("brown", vec![1, 10]);
    table.insert("red", vec![2, 100]);
    table.insert("orange", vec![3, 1000]);
    table.insert("yellow", vec![4, 10000]);
    table.insert("green", vec![5, 100000]);
    table.insert("blue", vec![6, 1000000]);
    table.insert("violet", vec![7, 10000000]);
    table.insert("grey", vec![8, 100000000]);
    table.insert("white", vec![9, 1000000000]);
    let mut res = String::new();
    
    for i in 0..3 {
        let col = iter.next().unwrap();
        
        if i != 2 {
            res += table.get(col).unwrap()[0].to_string().as_str();
        } else {
            print!("{}", res.parse::<i64>().unwrap() * table.get(col).unwrap()[1]);
        }
    }
}