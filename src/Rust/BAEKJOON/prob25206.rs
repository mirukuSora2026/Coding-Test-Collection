//! 너의 평점은 - 25206
//! 대학 평점은, (학점 * 과목평점) / (모든 학점의 합)

use std::io::{self, Read};

fn main() {
    let mut inp = String::new();
    io::stdin().read_to_string(&mut inp).unwrap();
    let mut iter = inp.split_whitespace();
    let mut sum1 = 0.0;
    let mut sum2 = 0.0;
    for _ in 0..20 {
        let _ = iter.next().unwrap();
        let score = iter.next().unwrap().parse::<f64>().unwrap();
        let grade = iter.next().unwrap();

        if grade == "P" { continue; }

        let point = match grade {
            "A+" => 4.5,
            "A0" => 4.0,
            "B+" => 3.5,
            "B0" => 3.0,
            "C+" => 2.5,
            "C0" => 2.0,
            "D+" => 1.5,
            "D0" => 1.0,
            _ => 0.0
        };

        sum1 += score * point;
        sum2 += score;
    }

    println!("{:.6}", sum1 / sum2)
}