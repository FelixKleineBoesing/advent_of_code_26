use std::cmp::max;
use std::cmp::min;
use std::fs;
use std::collections;
use std::collections::{HashMap, HashSet};
use unicode_segmentation::UnicodeSegmentation;

const POSSIBLE_BARCODES: [&str; 6]  = ["r", "o", "y", "g", "b", "v"];
const WILDCARD_CHAR: u8 = b'?';

fn part1(input: &str) -> i64 {
    let barcodes: Vec<&[u8]> = input.trim().lines().map(|l| l.as_bytes()).collect();
    let mut number_instructions: i64 = 0 as i64;
    for barcode in barcodes {
        let mut barcode_length: i64 = barcode.len() as i64;
        for seq_length in 1..barcode_length {
            let mut number_seqs = barcode_length / seq_length as i64;
            let mut values_different: bool = false;
            for column_number in 0..seq_length {
                let mut column_value: u8 = WILDCARD_CHAR;
                if values_different {
                    break
                }
                for row_number in 0..number_seqs {
                    let value = barcode[(row_number*seq_length+column_number) as usize];
                    if value == column_value || column_value == WILDCARD_CHAR {
                        if column_value == WILDCARD_CHAR && value != WILDCARD_CHAR {
                            column_value = value
                        }
                    } else {
                        values_different = true;
                        break
                    }
                }
            }
            if !values_different {
                break
            }
            println!("seq length{}",seq_length);
        }
    }

    return 0.0 as i64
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
