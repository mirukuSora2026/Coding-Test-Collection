//! 단어 공부 - 1157
//!
//! 가장 많이 등장한 알파벳을 출력한다.
//!
//! 하지만 가장 많이 등장한 알파벳이 여러 개라면, `?`를 출력해야한다.


use std::io;
use std::collections::HashMap;

pub fn test() {
    main();
}

fn main() {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    let mut res: HashMap<String, i32> = HashMap::new();
    // HashMap의 특징 : 중복되는 Key는 받지 않는다.
    // HashMap<Key, Value>

    for i in inp.trim().chars() {
        *res.entry(i.to_string().to_uppercase()).or_insert(0) += 1;
        // HashMap에는 entry().or_insert()라는 문법이 있다.
        // entry : ()에 해당하는 키를 찾는다.
        // or_insert : 해당 키가 없다면, () 안의 값을 넣는다.
        // += 1 : 해당 Key에 있는 Value를 1 만큼 올린다.
        // *로 &mut i32를 역참조한다. (or_insert()는 i32가 아닌,
        //                           가변 참조(&mut i32)를 반환하기 때문에,
        //                           E0368 컴파일 오류가 날 수 있다.)]
    }

    let mut ans = "?";
    let max_val = res.values().max().unwrap();
    // res.values()를 하면 Value를 다 가져온다.
    // max()로 최댓값을 가져오고 Option<>을 unwrap()으로 뺀다.

    let mut fnd = 0;
    // 최댓값 알파벳이 몇 개인지 기록한다.

    for (k, v) in &res {
        if v == max_val {
            ans = k;
            fnd += 1;
        }
    }

    if fnd > 1 { print!("?") }
    else { println!("{}", ans) }
}