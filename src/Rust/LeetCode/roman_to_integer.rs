struct Solution;

impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        let mut sum: Vec<i32> = Vec::new();
        let mut res: i32 = 0;

        for i in s.chars() {
            match i {
                'I' => {
                    sum.push(1);
                }
                'V' => {
                    sum.push(5);
                }
                'X' => {
                    sum.push(10);
                }
                'L' => {
                    sum.push(50);
                }
                'C' => {
                    sum.push(100);
                }
                'D' => {
                    sum.push(500);
                }
                'M' => {
                    sum.push(1000);
                }
                _ => {
                }
            }
        }
        sum.push(0);

        let mut val: i32 = 0;
        loop {
            if sum[val as usize] == 0 { break; }

            if sum[(val + 1) as usize] != 0 && sum[val as usize] < sum[(val + 1) as usize] {
                res -= sum[val as usize];
            } else {
                res += sum[val as usize];
            }

            val += 1;
        }
        return res;
    }
}

pub fn test() {
    main();
}

fn main() {
    println!("{:?}", Solution::roman_to_int("III".to_string())); // 3
    println!("{:?}", Solution::roman_to_int("LVIII".to_string())); // 58
    println!("{:?}", Solution::roman_to_int("MCMXCIV".to_string())); // 1994
}