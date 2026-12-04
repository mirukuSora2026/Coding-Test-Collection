//! 알람 시계 - 2884

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut iter = input.split_whitespace();

    let h = iter.next().unwrap().parse::<i32>().unwrap();
    let m = iter.next().unwrap().parse::<i32>().unwrap();
    let new_min = (h * 60 + m - 45 + 1440) % 1440;
    // 0시 30분에서 -45를 하면 0시 -15분이 됨.
    // 근데 % 연산에서는 음수를 넣으면 계산이 망가짐.
    // 그래서 하루는 1440분이므로, 하루 치 시간을 미리 더하면
    // 어제 시간이 되어 항상 양수가 됨.
    // 그리고나서 % 1440을 하여 24시간이 넘는 것을 막는다. (1440을 1~N번 빼는 것과 같음)

    print!("{} {}", new_min / 60i32, new_min % 60);
}