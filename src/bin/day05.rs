use std::fs;

fn addition(new_number: i64) -> impl Fn(i64) -> i64 {
    move |current_number| current_number * 10 + new_number
}

fn multiply(new_number: i64) -> impl Fn(i64) -> i64 {
    move |current_number| current_number * new_number
}

fn divide(new_number: i64) -> impl Fn(i64) -> i64 {
    move |current_number| current_number / new_number
}

fn replace_numbers(to_replace_number: i64, new_number: i64) -> impl Fn(i64) -> i64 {
    move |current_number| {
        current_number
            .to_string()
            .replace(&to_replace_number.to_string(), &new_number.to_string())
            .parse()
            .unwrap()
    }
}

fn octal(current_number: i64) -> i64 {
    format!("{:o}", current_number).parse().unwrap()
}

fn backspace(current_number: i64) -> i64 {
    current_number / 10
}

fn part1(input: &str) -> i64 {

    let functions: Vec<Box<dyn Fn(i64) -> i64>> = vec![
        Box::new(addition(9)),
        Box::new(octal),
        Box::new(backspace),
        Box::new(replace_numbers(9, 10)),
        Box::new(multiply(9)),
        Box::new(divide(9)),
    ];

    let start_number: i64 = 0;



    return 0
}


fn part2(input: &str) -> i64 {

    0
}


fn main() {
    let input_example = fs::read_to_string("input/day05/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day05/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day05/part2.txt").expect("put your puzzle input in input/day01_example.txt");

    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2 Example: {}", part2(&input_example));
    println!("Part 2: {}", part2(&input2));
}
