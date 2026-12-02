#![feature(hash_map_macro)]
use std::{hash_map, io::stdin};

fn main() {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    let input = input.trim();

    part1(input);
    part2(input);
}

fn part2(input: &str) {
    let mut counts = hash_map! { 'r' => 0, 'o' => -1, 'y'=> -1, 'g'=> -1, 'b'=> -1, 'v'=> -1 };
    for c in input.chars() {
        *counts.entry(c).or_default() += 1;
    }
    let s = counts.values().map(|x| x * 6).sum::<i32>();
    println!("distance: {:#?}", s + 25);
}

fn part1(input: &str) {
    let mut distance = 0;
    let mut from = 0; // r
    for c in input.chars() {
        let to = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unknown char {c}"),
        };

        let diff = ((to - from) as i32).rem_euclid(6); // stick between 0 - 6
        distance += if diff == 0 { 6 } else { diff };
        from = to;
    }

    println!("distance: {:#?}", distance);
}
