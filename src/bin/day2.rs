use std::collections::HashMap;

use adventofcode2026::get_day_content;

fn get_num(c: &char) -> i32 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => 0,
    }
}

/// from y -> 3 ||
/// to   o -> 2
///
/// from > to   => to + (max - from) ||
/// to   > from => to - from ||
/// to   = from => 6
fn get_dist(from: &char, to: &char) -> i32 {
    let (from, to) = (get_num(from), get_num(to));
    if from > to {
        to + (6 - from)
    } else if to > from {
        to - from
    } else {
        6
    }
}

fn part_one(input: &str) -> i32 {
    let mut program = input.trim().chars();
    let mut from = 'r';

    let mut res = 0;

    while let Some(curr_prog) = program.next() {
        res += get_dist(&from, &curr_prog);
        from = curr_prog;
    }

    res
}

fn part_two(input: &str) -> i32 {
    let mut program = input.trim().chars();

    let mut counts: HashMap<char, i32> = HashMap::new();
    while let Some(ch) = program.next() {
        *counts.entry(ch).or_default() += 1;
    }

    // {'r': 2, 'y': 2, 'b': 2}

    let mut from = 'r';
    let i = counts.get(&from).unwrap();
    let mut res = calc_dist_for_count(i+1);
    counts.remove(&from);

    while counts.len() > 0 {
        let (curr_from, dist) = get_top_dist(&from, counts.keys().collect());
        let i = counts.get(&curr_from).unwrap();

        res += calc_dist_for_count(i.clone()) + dist;
        counts.remove(&curr_from);
        from = curr_from;
    }

    res
}

fn get_top_dist(from: &char, arr: Vec<&char>) -> (char, i32) {
    let (mut to, mut dist) = (arr[0], get_dist(from, arr[0]));
    for c in arr {
        let curr = get_dist(from, c);
        if curr > dist || (curr == dist && get_num(c) > get_num(to)) {
            to = c;
            dist = curr;
        }
    }
    (*to, dist)
}

fn calc_dist_for_count(i: i32) -> i32 {
    if i > 1 {
        return (i - 1) * 6;
    }
    return 0;
}

fn main() {
    let (part1, part2) = get_day_content(2);
    println!("part 1: {}", part_one(&part1));

    let part2_input = part2.unwrap_or(part1);
    println!("part 2: {}", part_two(&part2_input));
}
