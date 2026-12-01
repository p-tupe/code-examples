use std::io::{Read, stdin};

pub fn input_numbers() -> Vec<i32> {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    input
        .split_whitespace()
        .map(|k| k.parse().unwrap())
        .collect()
}
