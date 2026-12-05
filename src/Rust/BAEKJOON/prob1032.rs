//! 명령 프롬포트 - 1032
//!
//! 들어오는 문자의 길이는 다 같기 때문에,
//! 하나를 기준으로 삼아서 비교해도 된다.

use std::io;
use std::io::Read;

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();

    let times: i32 = iter.next().unwrap().parse().unwrap();
    let def: String = iter.next().unwrap().to_string();
    let mut res: Vec<char> = def.chars().collect();

    for _ in 1..times {
        let new1 = iter.next().unwrap().to_string();
        for j in 0..new1.len() {
            if def.chars().nth(j) != new1.chars().nth(j) {
                res[j] = '?';
            }
        }
    }

    println!("{}", res.iter().collect::<String>());
    // iter()로 모든 Vec 내부 값을 가져와서 String으로 모은다.
}

pub fn test() {
    main()
}
