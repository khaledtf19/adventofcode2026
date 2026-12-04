use adventofcode2026::get_day_content;

// #...#
// .....
// .....
// .....
// #...#
// (a1,a2) , (b1,b2)
// b2 - a2 =
// 2
// (c1 = a1 + 2, c2 = a2)
// (d1 = b1 + 2, d2 = b2)

struct Point(usize, usize);

fn get_all_trees_in_line(y: usize, line: &str) -> Vec<Point> {
    let mut points = vec![];

    for (x, kind) in line.chars().enumerate() {
        if kind == '#' {
            points.push(Point(y, x));
        }
    }

    points
}

/// this will return true only if there is a tree
/// else false
fn check_tree_at_point(map: &[&str], point: Point) -> bool {
    map.get(point.0).and_then(|row| row.as_bytes().get(point.1)) == Some(&b'#')
}

fn part_one(map: &str) -> u64 {
    let map: Vec<&str> = map.lines().collect();
    let mut res = 0;
    for (y, line) in map.iter().enumerate() {
        let points = get_all_trees_in_line(y, line);
        for (i, point_a) in points.iter().enumerate() {
            for point_b in points.iter().skip(i + 1) {
                // (a1,a2) , (b1,b2)
                // b2 - a2 =
                // 2
                // (c1 = a1 + 2, c2 = a2)
                // (d1 = b1 + 2, d2 = b2)
                let move_by = point_b.1 - point_a.1;
                if check_tree_at_point(&map, Point(point_a.0 + move_by, point_a.1))
                    && check_tree_at_point(&map, Point(point_b.0 + move_by, point_b.1))
                {
                    res += 1;
                }
            }
        }
    }
    res
}

fn part_two(map: &str) -> u64 {
    todo!()
}

fn main() {
    let (part1, part2) = get_day_content(3);
    println!("part 1: {}", part_one(&part1));

    let part2_input = part2.unwrap_or(part1);
    println!("part 2: {}", part_two(&part2_input));
}
