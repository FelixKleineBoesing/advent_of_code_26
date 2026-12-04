use std::fs;
use std::collections;

fn move_items_and_insert_number(top: &mut [(String, i32); 3], pos: usize, number: String, count: i32, direction_right: bool) {
    if direction_right {
        top[pos..].rotate_right(1);
    } else {
        top[pos..].rotate_left(1);
    }
    top[pos] = (number, count);
}


fn part1(input: &str) -> u64 {
    let mut number_counts: collections::HashMap<String, i32> = collections::HashMap::new();
    for number in input.lines() {
        *number_counts.entry(number.to_string()).or_insert(0) += 1;
    }
    let mut top: [(String, i32); 3] = [("0".to_string(), 0), ("0".to_string(), 0), ("0".to_string(), 0)];
    for (number, count) in number_counts.into_iter() {
        if count > top[0].1 {
            move_items_and_insert_number(&mut top, 0, number, count, true);
        } else if count > top[1].1 {
            move_items_and_insert_number(&mut top, 1, number, count, true);
        } else if count > top[2].1 {
            move_items_and_insert_number(&mut top, 2, number, count, true);
        }
    }
    let mut multiplied_number: i64 = 1;
    for (number, _) in top.iter() {
        multiplied_number *= number.parse::<i64>().unwrap();
    }
    return multiplied_number as u64;
}


fn part2(input: &str) -> u64 {
    let mut number_counts: collections::HashMap<String, i32> = collections::HashMap::new();
    let number_of_lines = input.lines().count() as i32;
    for number in input.lines() {
        *number_counts.entry(number.to_string()).or_insert(0) += 1;
    }

    let mut bottom: [(String, i32); 3] = [("0".to_string(), number_of_lines), ("0".to_string(), number_of_lines), ("0".to_string(), number_of_lines)];
    for (number, count) in number_counts.into_iter() {
        if count < bottom[0].1 {
            move_items_and_insert_number(&mut bottom, 0, number, count, true);
        } else if count < bottom[1].1 {
            move_items_and_insert_number(&mut bottom, 1, number, count, true);
        } else if count < bottom[2].1 {
            move_items_and_insert_number(&mut bottom, 2, number, count, true);
        }
    }
    let mut multiplied_number: i64 = 1;
    for (number, _) in bottom.iter() {
        multiplied_number *= number.parse::<i64>().unwrap();
    }
    return multiplied_number as u64;
}






fn main() {
    let input_example = fs::read_to_string("../../input/day01/day01_example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("../../input/day01/day01_part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("../../input/day01/day01_part2.txt").expect("put your puzzle input in input/day01_example.txt");


    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input2));
}
