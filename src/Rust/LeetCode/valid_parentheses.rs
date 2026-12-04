struct Solution;

impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut vals: Vec<char> = Vec::new();

        for i in s.chars() {
            if i == '(' || i == '{' || i == '[' {
                vals.push(i);
            } else if i == ')' {
                if vals.last() != Some(&'(') { return false; }
                else { vals.pop(); }
            } else if i == '}' {
                if vals.last() != Some(&'{') { return false; }
                else { vals.pop(); }
            } else if i ==']' {
                if vals.last() != Some(&'[') { return false; }
                else { vals.pop(); }
            }
        }

        vals.is_empty()
    }
}

pub fn test() {
    main();
}

fn main() {
    println!("{:?}", Solution::is_valid("()".to_string()));
    println!("{:?}", Solution::is_valid("()[]{}".to_string()));
    println!("{:?}", Solution::is_valid("(]".to_string()));
    println!("{:?}", Solution::is_valid("([)]".to_string()));
}
