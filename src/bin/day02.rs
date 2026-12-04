use std::fs;
use std::collections;


const PATH_ORDER: str = ["r", "o", "y", "g", "b", "v"];

fn get_dist_hashmap(path_order: [str; 6]) {
    let mut waypoint_distance_outer: HashMap<str, HashMap> = HashMap::new();
    let index: i8 = 0;
    for from_waypoint in path_order.iter() {
        let mut waypoint_distance_inner: HashMap<str, i8> = HashMap::new();
        for to_waypoint in path_order.iter() {
            waypoint_distance_inner.entry(from_waypoint).or_insert(0);
        }
        index += 1
    }
}


fn part1(input: &str) -> u64 {
    robot_path = fs::read(input)


}


fn part2(input: &str) -> u64 {

}






fn main() {
    let input_example = fs::read_to_string("input/day02/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day02/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day02/part2.txt").expect("put your puzzle input in input/day01_example.txt");


    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input2));
}
