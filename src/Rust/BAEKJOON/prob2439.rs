//! 별 찍기 - 2 - 2439

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let times = inp.trim().parse::<usize>().unwrap();
    let mut stars = String::new();

    for _ in 0..times {
        stars += "*";
        println!("{:>times$}", stars);
        // :>10은 10칸 오른쪽 정렬이다.
        // 10에 변수를 넣고 싶다면 `<변수명>$`을 해줘야한다.
    }
}