use std::collections::HashMap;

use adventofcode2026::get_day_content;

fn part_one(input: &str) -> i32 {
    let mut counts: HashMap<i32, u32> = HashMap::new();
    for line in input.lines() {
        let value: i32 = line.trim().parse().unwrap();
        *counts.entry(value).or_default() += 1;
    }

    let mut top: Vec<(i32, u32)> = counts.into_iter().collect();

    top.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    top.iter()
        .take(3)
        .map(|&(value, _)| value)
        .product()
}

fn part_two(input: &str) -> i32 {
    let mut counts: HashMap<i32, u32> = HashMap::new();
    for line in input.lines() {
        let value: i32 = line.trim().parse().unwrap();
        *counts.entry(value).or_default() += 1;
    }

    let mut top: Vec<(i32, u32)> = counts.into_iter().collect();

    top.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    top.iter()
        .take(3)
        .map(|&(value, _)| value)
        .product()
}

fn main() {
    let (part1, part2) = get_day_content(1);

    println!("part 1: {}", part_one(&part1));

    let part2_input = part2.unwrap_or(part1);

    println!("part 2: {}", part_two(&part2_input));
}
