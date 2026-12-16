use std::collections::HashSet;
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

fn apply_functions(numbers: HashSet<i64>, functions: &Vec<Box<dyn Fn(i64) -> i64>>) -> HashSet<i64> {
    let mut distinct_numbers: HashSet<i64> = HashSet::new();
    for number in numbers {
        for function in functions {
            let mut new_number = function(number);
            distinct_numbers.insert(new_number.clone());
        }
    }
    distinct_numbers
}

fn part1(functions: &Vec<Box<dyn Fn(i64) -> i64>>) -> i64 {

    let start_number: i64 = 0;
    let mut distinct_numbers_start: HashSet<i64> = HashSet::new();
    distinct_numbers_start.insert(start_number);
    let distinct_numbers_first = apply_functions(distinct_numbers_start, &functions);
    let distinct_numbers_second = apply_functions(distinct_numbers_first, &functions);
    let distinct_numbers_third = apply_functions(distinct_numbers_second, &functions);

    let mut numbers_sum: i64 = 0;
    for number in distinct_numbers_third {
        numbers_sum += number;
    }

    return numbers_sum;
}


fn part2(functions: &Vec<Box<dyn Fn(i64) -> i64>>) -> i64 {
    let start_number: i64 = 0;
    let mut queue_numbers_set: HashSet<i64> = HashSet::new();
    let mut seen_numbers: HashSet<i64> = HashSet::new();
    seen_numbers.insert(start_number);
    let mut queue_numbers: Vec<i64> = Vec::new();
    queue_numbers.push(start_number);
    queue_numbers_set.insert(start_number);
    while !queue_numbers.is_empty() {
        let mut next_number = queue_numbers.pop().unwrap();
        queue_numbers_set.remove(&next_number);
        for function in functions {
            let mut new_number = function(next_number);
            if seen_numbers.contains(&new_number) || new_number >= 10000{
                continue
            } else {
                seen_numbers.insert(new_number);
            }
            if !queue_numbers_set.contains(&new_number) && new_number < 10000 {
                queue_numbers_set.insert(new_number);
                queue_numbers.push(new_number);
            }
        }
    }
    let mut numbers_sum: i64 = 0;
    for number in seen_numbers {
        numbers_sum += number;
    }
    return numbers_sum

}


fn main() {
    let functions_example: Vec<Box<dyn Fn(i64) -> i64>> = vec![
        Box::new(addition(9)),
        Box::new(octal),
        Box::new(backspace),
        Box::new(replace_numbers(1, 9)),
        Box::new(multiply(9)),
        Box::new(divide(2)),
    ];

    let functions_part1: Vec<Box<dyn Fn(i64) -> i64>> = vec![
        Box::new(addition(5)),
        Box::new(addition(7)),
        Box::new(octal),
        Box::new(backspace),
        Box::new(replace_numbers(0, 9)),
        Box::new(replace_numbers(1, 9)),
        Box::new(multiply(9)),
        Box::new(multiply(7)),
        Box::new(divide(3)),
    ];

    let functions_part2: Vec<Box<dyn Fn(i64) -> i64>> = vec![
        Box::new(addition(5)),
        Box::new(addition(7)),
        Box::new(octal),
        Box::new(backspace),
        Box::new(replace_numbers(0, 9)),
        Box::new(replace_numbers(1, 9)),
        Box::new(multiply(9)),
        Box::new(multiply(7)),
        Box::new(divide(3)),
    ];

    println!("Part Example: {}", part1(&functions_example));
    println!("Part 1: {}", part1(&functions_part1));
    println!("Part 2 Example: {}", part2(&functions_example));
    println!("Part 2: {}", part2(&functions_part2));
}
