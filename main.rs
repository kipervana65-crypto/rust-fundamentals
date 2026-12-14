use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut sum: i64 = 0;
    for token in input.split_whitespace() {
        let num: i64 = token.parse().unwrap();
        sum += num;
        println!("{sum}");
    }
}
