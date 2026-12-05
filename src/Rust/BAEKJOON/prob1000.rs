//! A + B - 1000

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input: String = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut iter = input.split_whitespace();
   // split_whitespace()는 문자열을 공백을 기준으로 나누고
    // Iterator를 구현하는 반복자를 반환하는 메서드다.

    // iter.next().unwrap()을 이용해
    // 반복자 내부의 값을 순차적으로 꺼낼 수 있다.

    // next()는 반복자의 내부 상태를 변경하는 메서드이므로
    // iter를 mut으로 선언해야 한다.

    // next()를 호출하면 현재 요소를 반환하고
    // 다음 요소를 가리키도록 반복자의 상태가 변경된다.
    
    print!("{}", iter.next().unwrap().parse::<i64>().unwrap() +
                 iter.next().unwrap().parse::<i64>().unwrap());
}
