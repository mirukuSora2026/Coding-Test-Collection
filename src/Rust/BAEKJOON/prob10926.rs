//! ??! - 10926

use std::io;

pub fn test() {
    main();
}

fn main() {
    let mut input: String = String::new();

    io::stdin().read_line(&mut input).unwrap();

    print!("{}??!", input.trim());
}