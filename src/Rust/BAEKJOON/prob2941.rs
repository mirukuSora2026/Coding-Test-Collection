//! 크로아티아 알파벳 - 2941

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let croatia = ["c=", "c-", "dz=", "d-", "lj", "nj", "s=", "z="];
    // 크로아티아 알파벳들
    
    for i in croatia {
        inp = inp.replace(i, "#");
        // 크로아티아 알파벳들을 하나씩 가져오며,
        // inp: String에 있는 값들을 수정한다.
        // z=랑 dz=가 있을 때는 dz=를 먼저 해야하므로 순서가 중요하다.
    }

    print!("{}", inp.trim().len())
    // `\n`도 길이에 포함되므로, trim()으로 제외한다.
}
