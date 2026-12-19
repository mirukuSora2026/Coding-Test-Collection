//! 그룹 단어 체커 - 1316

use std::io::{self, Read};

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let vals: Vec<String> = inp.split_whitespace()
        .skip(1)
        .map(|s| s.to_string())
        .collect();
    let mut ans = vec![true; vals.len()];

    for i in 0..vals.len() {
        let chars = vals[i].chars();
        let mut res: Vec<char> = Vec::new();

        for j in chars {
            if res.last() != Some(&j) && res.contains(&j) {
                ans[i] = false;
                break;
            } else {
                res.push(j);
            }
        }
    }

    print!("{}", ans.iter().filter(|&&x| x).count())
}