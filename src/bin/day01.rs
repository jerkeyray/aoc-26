use std::collections::HashMap;
use std::fs;

// parse input, hashmap, sort by val, part1 rev, part2 direct return prod of first 3 vals.

fn part1(entries: &[(&i32, &i32)]) -> i32 {
    entries.iter().rev().take(3).map(|(key, _)| **key).product()
}

fn part2(entries: &[(&i32, &i32)]) -> i32 {
    entries.iter().take(3).map(|(key, _)| **key).product()
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("failed to read input");

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for x in input.split_whitespace() {
        let n = x.parse::<i32>().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.iter().collect();

    entries.sort_unstable_by(|a, b| a.1.cmp(b.1));

    println!("Part1: {}", part1(&entries));
    println!("Part2: {}", part2(&entries));
}
