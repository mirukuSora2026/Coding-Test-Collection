//! 막대기 - 1094

use std::io;
use std::collections::HashMap;

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let n = inp.trim().parse::<i32>().unwrap();
    let mut map: HashMap<i32, i32> = HashMap::new();
    map.insert(64, 1);

    while map.iter().map(|(k, v)| k * v).sum::<i32>() != n {
        let min_val = map.keys().min().copied().unwrap();

        // 막대기를 제거하기 전의 총길이
        let total = map.iter()
            .map(|(k, v)| k * v)
            .sum::<i32>();

        // 잘린 막대기 절반을 버릴 수 있는지 확인
        let can_discard = total - min_val / 2 >= n;

        // 기존 막대기 하나 제거
        if *map.get(&min_val).unwrap() == 1 {
            map.remove(&min_val);
        } else {
            *map.get_mut(&min_val).unwrap() -= 1;
        }

        // 잘린 막대기 추가
        *map.entry(min_val / 2).or_insert(0) +=
            if can_discard { 1 } else { 2 };
    }

    print!("{}", map.values().sum::<i32>());

    // 사실 Rust에선 1줄만에 풀 수 있다.
    // print!("{}", n.count_ones()); 라는 문법인데,
    // 이 문제의 막대의 길이는 모두 2의 거듭제곱이라서,
    // 그냥 이진수로 바꾸고 그 이진수에서 1의 갯수 가져오면 끝이다.
}