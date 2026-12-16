use std::collections::{HashMap, HashSet};
use std::fs;


fn parse_edges(input: &str) -> HashMap<&str, Vec<&str>> {
    let mut edges: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input.lines() {
        let (from, tos) = line.split_once('-').unwrap();
        for to in tos.split(',') {
            edges.entry(from).or_default().push(to);
            edges.entry(to).or_default().push(from);
        }
    }
    edges
}


fn part1(input_edges: String) -> i64 {
    let edges = parse_edges(&input_edges);
    let max_node: i64 = edges
        .keys()
        .map(|k| k.parse::<i64>().unwrap())
        .max()
        .unwrap();

    let mut number_array: Vec<Vec<i64>> = Vec::new();
    let square_length = max_node ^ 0.5;
    for i in 0..


    return 0
}


fn part2(input_edges: String) -> i64 {


    return 0
}


fn main() {
    let input_example = fs::read_to_string("input/day04/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day04/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day04/part2.txt").expect("put your puzzle input in input/day01_example.txt");

    println!("Part Example: {}", part1(input_example));
    println!("Part 1: {}", part1(input));
    println!("Part 2 Example: {}", part2(input_example));
    println!("Part 2: {}", part2(input2));
}
