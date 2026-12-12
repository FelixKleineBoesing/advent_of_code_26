use std::cmp::max;
use std::cmp::min;
use std::fs;
use std::collections;
use std::collections::{HashMap, HashSet};
use unicode_segmentation::UnicodeSegmentation;


fn part1(input: &str) -> i64 {
    let forest_graph: Vec<&[u8]> = input.trim().lines().map(|l| l.as_bytes()).collect();
    let number_of_lines: usize = forest_graph[0].len();
    let mut squares: HashSet<(i64, i64, i64)> = HashSet::new();
    for x in 0..number_of_lines - 1 {
        for y in 0..number_of_lines - 1 {
            if forest_graph[x][y] == b'#' {
                let mut max_number_steps: i64 = min(number_of_lines as i64 - x as i64 - 1, number_of_lines as i64 - y as i64 - 1);
                if max_number_steps > 0 {
                    for z in 1..max_number_steps + 1 {
                        if forest_graph[x + z as usize][y + z as usize] == b'#' {
                            if forest_graph[x as usize][y + z as usize] == b'#' && forest_graph[x + z as usize][y as usize] == b'#' {
                                squares.insert((x as i64, y as i64, z));
                            }
                        }
                    }
                }
            }
        }
    }
    return squares.len() as i64;
}




fn part2(input: &str) -> i64 {

    let forest_graph: Vec<&[u8]> = input.trim().lines().map(|l| l.as_bytes()).collect();
    let number_of_lines: usize = forest_graph[0].len();
    let mut squares: HashSet<(i64, i64, i64, i64)> = HashSet::new();
    let is_tree = |x: i64, y: i64| -> bool {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else { return false };
        forest_graph.get(x).and_then(|row| row.get(y)) == Some(&b'#')
    };
    for x in 0..number_of_lines - 1 {
        for y in 0..number_of_lines - 1 {
            if forest_graph[x][y] == b'#' {
                let mut max_number_steps_x: i64 = number_of_lines as i64 - x as i64 - 1;
                let mut max_number_steps_y: i64 = number_of_lines as i64 - y as i64 - 1;
                if max_number_steps_x > 0 && max_number_steps_y > 0 {
                    for x_cursor in 0..max_number_steps_x + 1 {
                        for y_cursor in 1..max_number_steps_y + 1 {
                            let (x, y, dx, dy) = (x as i64, y as i64, x_cursor, y_cursor);
                            if is_tree(x + dx, y + dy)
                                && is_tree(x + dx + dy, y + dy - dx)
                                && is_tree(x + dy, y - dx)
                            {
                                squares.insert((x, y, dx, dy));
                            }

                        }
                    }
                }
            }
        }
    }
    return squares.len() as i64;
}


fn main() {
    let input_example = fs::read_to_string("input/day03/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day03/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day03/part2.txt").expect("put your puzzle input in input/day01_example.txt");

    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2 Example: {}", part2(&input_example));
    println!("Part 2: {}", part2(&input2));
}
