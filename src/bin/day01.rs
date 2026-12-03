use std::fs;
use std::collections;

fn move_items_and_insert_number(top: &mut [(String, i32); 3], pos: usize, number: &str, count: i32) {
    top[pos..].rotate_right(1);
    top[pos] = (number.to_string(), count);
}

fn part1(input: &str) -> u64 {
    let mut number_counts: collections::HashMap<String, i32> = collections::HashMap::new();
    for number in input.lines() {
        *number_counts.entry(number.to_string()).or_insert(0) += 1;
    }
    let mut top: [(String, i32); 3] = [("0".to_string(), 0), ("0".to_string(), 0), ("0".to_string(), 0)];
    for (number, count) in number_counts.into_iter() {
        if count > top[0].1 {
            move_items_and_insert_number(&mut top, 0, number, count);
        } else if count > top[1].1 {
            move_items_and_insert_number(&mut top, 1, number, count);
        } else if count > top[2].1 {
            move_items_and_insert_number(&mut top, 2, number, count);
        }
    }
    let mut multiplied_number: i64 = 1;
    for (number, _) in top.iter() {
        multiplied_number *= number.parse::<i64>().unwrap();
    }
    return multiplied_number as u64;
}


fn main() {
    let input_example = fs::read_to_string("input/day01_example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day01.txt").expect("put your puzzle input in input/day01_example.txt");


    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
}
