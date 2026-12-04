struct Solution;

impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        let char_x: Vec<char> = x.to_string().chars().collect();
        let size_x: i32 = char_x.len() as i32;

        if size_x % 2 != 0 {
            let mut right: i32 = size_x / 2;
            let mut left: i32 = size_x / 2;

            while left >= 0
                && right < size_x
            {
                if char_x[left as usize] == char_x[right as usize] {
                    right += 1;
                    left -= 1;
                } else {
                    return false;
                }
            }
        } else {
            let mut right: i32 = size_x / 2;
            let mut left: i32 = (size_x / 2) - 1;

            while left >= 0
                && right < size_x
            {
                if char_x[left as usize] == char_x[right as usize] {
                    right += 1;
                    left -= 1;
                } else {
                    return false;
                }
            }
        }

        return true;
    }
}

pub fn test() {
    main();
}

fn main() {
    println!("{}", Solution::is_palindrome(121));
    println!("{}", Solution::is_palindrome(10));
}
