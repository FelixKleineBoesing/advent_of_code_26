use std::fs;


fn addition(current_number: i64, new_number: i64) -> i64 {
    current_number * 10 + new_number
}

fn multiply(current_number: i64, new_number: i64) -> i64 {
    current_number * new_number
}

fn divide(current_number: i64, new_number: i64) -> i64 {
    current_number / new_number
}

fn replace_numbers(current_number: i64, to_replace_number: i64, new_number: i64) -> i64 {
    string_number = current_number.to_string();
    string_number = string_number.replace(&to_replace_number.to_string(), &new_number.to_string());
    string_number.parse::<i64>().unwrap()
}

fn octal(current_number: i64) -> i64 {
    format!("{:o}", current_number).parse().unwrap()
}

fn backspace(current_number: i64) -> i64 {
    current_number / 10
}

fn part1(input: &str) -> i64 {

}


fn part2(input: &str) -> i64 {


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
