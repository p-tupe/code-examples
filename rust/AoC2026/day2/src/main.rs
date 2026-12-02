#![feature(hash_map_macro)]
use std::{hash_map, io::stdin};

fn main() {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    let input = input.trim();

    part1(input);
    // part2(input);
}

#[allow(unused)]
fn part2(input: &str) {
    let mut counts = hash_map! { 'r' => 0, 'o' => -1, 'y'=> -1, 'g'=> -1, 'b'=> -1, 'v'=> -1 };
    for c in input.chars() {
        *counts.entry(c).or_default() += 1;
    }
    let s = counts.values().map(|x| x * 6).sum::<i32>();
    println!("distance: {:#?}", s + 25);
}

#[allow(unused)]
fn part1(input: &str) {
    let distances = [
        //r o  y  g  b  v
        [6, 5, 4, 3, 2, 1], // r
        [1, 6, 5, 4, 3, 2], // o
        [2, 1, 6, 5, 4, 3], // y
        [4, 2, 1, 6, 5, 4], // g
        [4, 3, 2, 1, 6, 5], // b
        [5, 4, 3, 2, 1, 6], // v
    ];
    let mut idx = hash_map! { 'r' => 0, 'o' => 1, 'y'=> 2, 'g'=> 3, 'b'=> 4, 'v'=> 5 };
    let mut src = 0; // r
    let mut distance = 0;
    for c in input.chars() {
        let dest = idx[&c];
        distance += distances[dest][src];
        src = dest;
    }

    println!("distance: {:#?}", distance);
}
