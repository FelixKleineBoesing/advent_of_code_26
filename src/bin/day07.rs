use std::collections::{HashMap, HashSet};
use std::fs;

#[derive(Debug)]
enum Position<'a> {
    At(i64, i64),
    Offset { dx: i64, dy: i64, from: &'a str },
    Between(&'a str, &'a str),
}

fn parse_coords(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> HashMap<&str, Position<'_>> {
    input
        .lines()
        .map(|line| {
            let (name, rest) = line.split_once(" is ").unwrap();
            let position = if let Some(coords) = rest.strip_prefix("at ") {
                let (x, y) = parse_coords(coords);
                Position::At(x, y)
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").unwrap();
                Position::Between(a, b)
            } else {
                let (offset, from) = rest.split_once(" from ").unwrap();
                let (dx, dy) = parse_coords(offset);
                Position::Offset { dx, dy, from }
            };
            (name, position)
        })
        .collect()
}

fn part1(input: &str) -> i64 {
    let position_map = parse(input);

    let mut shovel_located: bool = false;
    let mut nodes_to_resolve: Vec<&str> = Vec::new();
    let mut nodes_to_resolve_set: HashSet<&str> = HashSet::new();
    nodes_to_resolve.push("SHOVEL");
    nodes_to_resolve_set.insert("SHOVEL");
    while !shovel_located {
        

    }

    0
}


fn part2(input: &str) -> i64 {
    0
}


fn main() {
    let input_example = fs::read_to_string("input/day07/example.txt").expect("put your puzzle input in input/day07/example.txt");
    let input = fs::read_to_string("input/day07/part1.txt").expect("put your puzzle input in input/day07/part1.txt");
    let input2 = fs::read_to_string("input/day07/part2.txt").expect("put your puzzle input in input/day07/part2.txt");

    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2 Example: {:?}", part2(&input_example));
    println!("Part 2: {:?}", part2(&input2));
}
