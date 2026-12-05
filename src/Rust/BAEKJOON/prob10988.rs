//! 팰린드롬인지 확인하기 - 10988
//!
//! 팰린드롬은 `기러기`, `토마토`와 같이 앞과 뒤가 똑같은 문자이다.
//! 이 문제를 풀기 위해 투 포인터(Two Pointers) 알고리즘을 사용했다. 

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let chars: Vec<char> = inp.trim().chars().collect();

    if chars.len() % 2 != 0 {
        let mut left: i32 = (chars.len() / 2) as i32;
        let mut right: i32 = (chars.len() / 2) as i32;
        // 길이가 홀수 일 때는, 왼쪽과 오른쪽을 다 중앙에 맞춘다.
        // 0 1 2 3 4 5 6 7 8
        // <- left | right ->
        
        while left >= 0 && right < chars.len() as i32 {
            // left가 0보다 크고 right가 입력 받은 철자의 갯수보다 적어야 한다.
            if chars[left as usize] != chars[right as usize] {
                // 글씨가 다를 시 바로 끝낸다.
                print!("0");
                return;
            }

            left -= 1;
            right += 1;
            // 증감을 시켜 left와 right의 위치를 옮긴다. 
        }
    } else {
        let mut left: i32 = (chars.len() / 2) as i32 - 1;
        // 이번에는 길이가 홀수이기 때문에, 
        // left에 -1을 해준다.
         // 0 1 2 3 4 5 6 7 8 9 10 11
        //    <- left | | right ->
        let mut right: i32 = (chars.len() / 2) as i32;

        while left >= 0 && right < chars.len() as i32 {
            if chars[left as usize] != chars[right as usize] {
                print!("0");
                return;
            }

            left -= 1;
            right += 1;
        }
    }

    print!("{}", 1)
}
