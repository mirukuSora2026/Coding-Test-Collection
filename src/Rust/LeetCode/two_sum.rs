struct Solution;

// TODO: Hash Map으로 풀어보기!

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut res: Vec<i32> = vec![];

        for i in 0..nums.len() {
            for j in i + 1..nums.len() {
                if nums[i] + nums[j] == target {
                    res.push(i as i32);
                    res.push(j as i32);
                    break;
                }
            }
        }
        return res;
    }
}

pub fn test() {
    main();
}

fn main() {
    let nums: Vec<i32> = vec![2, 7, 11, 15];
    let target: i32 = 9;

    println!("{:?}", Solution::two_sum(nums, target));
}