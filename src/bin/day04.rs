use std::fs;

const POSSIBLE_BARCODES: [&str; 6]  = ["r", "o", "y", "g", "b", "v"];
const WILDCARD_CHAR: u8 = b'?';

/// True if every position matches the first occurrence of its column, wildcards matching anything.
fn has_period(barcode: &[u8], period: usize) -> bool {
    let mut columns = vec![WILDCARD_CHAR; period];
    for (i, &value) in barcode.iter().enumerate() {
        if value == WILDCARD_CHAR {
            continue;
        }
        let column = &mut columns[i % period];
        if *column == WILDCARD_CHAR {
            *column = value;
        } else if *column != value {
            return false;
        }
    }
    true
}

fn part1(input: &str) -> i64 {
    input
        .trim()
        .lines()
        .map(|line| {
            let barcode = line.as_bytes();
            (1..=barcode.len())
                .find(|&period| has_period(barcode, period))
                .unwrap_or(barcode.len()) as i64
        })
        .sum()
}


fn part2(input: &str) -> i64 {
    let barcodes: Vec<&[u8]> = input.trim().lines().map(|l| l.as_bytes()).collect();
    let number_of_lines: usize = barcodes.len();

    return 0.0 as i64;
}


fn main() {
    let input_example = fs::read_to_string("input/day04/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day04/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day04/part2.txt").expect("put your puzzle input in input/day01_example.txt");

    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2 Example: {}", part2(&input_example));
    println!("Part 2: {}", part2(&input2));
}
