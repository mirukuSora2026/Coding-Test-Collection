//! 설탕 배달 - 2839
//!
//! 일반적으로 5의 나머지에서 3을 하면 반례가 발생한다.
//!
//! 11일 때, `5 5 3`은 불가능한 조합이지만,
//! `5 3 3`은 가능한 조합이기 때문에,
//! 고려를 잘 해야한다.

use std::io;

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let kgs = inp.trim().parse::<i32>().unwrap();
    let mut val = kgs / 5;

    while val >= 0 {
        let remain = kgs - val * 5;
        if remain % 3 == 0 {
            print! ("{}", val + remain / 3);
            return
        }
        val -= 1;
    }

    print!("-1")
}