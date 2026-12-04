struct Solution;

impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut res = String::new();
        let mut boolean: Vec<bool> = vec![false; strs.len()];
        let mut inside: Vec<String> = Vec::new();

        if strs.is_empty() {
            return res;
        }

        for i in 0..strs.len() {
            inside.push(strs[i].clone());
        }

        let mut min_len = inside[0].chars().count();

        for s in &inside {
            if s.chars().count() < min_len {
                min_len = s.chars().count();
            }
        }

        for i in 0..min_len {
            let chars = inside[0].chars().nth(i).unwrap();

            for j in 0..inside.len() {
                let val = inside[j].chars().nth(i);

                if val == Some(chars) {
                    boolean[j] = true;
                } else {
                    boolean.fill(false);
                    break;
                }
            }

            if boolean.iter().all(|&b| b) {
                res.push(chars);
            } else {
                return res;
            }

            boolean.fill(false);
        }

        res
    }
}

pub fn test() {
    main();
}

fn main() {
    println!("{}", Solution::longest_common_prefix(
        vec!["flower".to_string(), "flow".to_string(), "flight".to_string()]
    ));

    println!("{}", Solution::longest_common_prefix(
        vec!["dog".to_string(), "racecar".to_string(), "car".to_string()]
    ));
}