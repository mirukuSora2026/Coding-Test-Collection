//! 알파벳 찾기 - 10809

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let str = inp.trim();
    // trim()을 이용 시, 문자열의 마지막에 `\n`을 없애준다.
    
    let mut res = vec![-1; 26];
    // Vec<i32> 안에 -1로 26개를 채운단 뜻이다.
    // 크기가 고정되어있을 시에는 vec!보단 그냥 [-1; 26]이 더 좋다.
    
    for i in 0..str.len() {
        let loc = (str.chars().nth(i).unwrap() as usize) - ('a' as usize);
        // char를 usize로 바꿀 시, ASCII 코드로 바뀌게 된다.
        
        // str[i]와 같은 문법은 러스트에선 오류를 일으킨다.
        // 그래서, chars()를 이용하여 char로 바꾸고, 거기서 nth(i)를 이용하여
        // i번째 글자를 가져온다.
        
        if res[loc] == -1 { res[loc] = i as i32; }
    }

    for i in 0..26 {
        print!("{} ", res[i])
        // res는 Vec<i32>이므로, 인덱싱이 적용된다.
    }
}
