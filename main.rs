use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let first = lines.next().unwrap().unwrap();
    let second = lines.next().unwrap().unwrap();
    let first: u32 = first.parse().unwrap();
    let second: u32 = second.parse().unwrap();

    println!("{first}");
    println!("{}", first+second);
    let _ = (&first, &second);
}
