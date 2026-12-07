use std::fs;
use std::collections;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;


const PATH_ORDER: [&str; 6] = ["r", "o", "y", "g", "b", "v"];
const SLICABLE_PATH_ORDER: [&str; 12] = ["r", "o", "y", "g", "b", "v", "r", "o", "y", "g", "b", "v"];


type DistHashmap<'a> = HashMap<&'a str, HashMap<&'a str, i8>>;


fn get_dist_hashmap(path_order: [&str; 6]) -> DistHashmap {
    let mut waypoint_distance_outer: DistHashmap = HashMap::new();
    let mut outer_index: i8 = 1;
    let number_of_waypoints: i8 = path_order.len() as i8;
    let mut distance: i8 = 0;
    for from_waypoint in path_order.into_iter() {
        let mut inner_index: i8 = 1;
        let mut waypoint_distance_inner: HashMap<&str, i8> = HashMap::new();
        for to_waypoint in path_order.into_iter() {
            distance = (outer_index>=inner_index) as i8 * number_of_waypoints - outer_index + inner_index;
            waypoint_distance_inner.entry(to_waypoint).or_insert(distance);
            inner_index += 1;
        }
        outer_index += 1;
        waypoint_distance_outer.entry(from_waypoint).or_insert(waypoint_distance_inner);
    }
    return waypoint_distance_outer;
}


fn get_distance_order(path_order: [&str; 6]) -> HashMap<&str, [&str; 6]> {
    let mut waypoint_distance_order: HashMap<&str, [&str; 6]> = HashMap::new();
    let number_of_waypoints: usize = path_order.len();
    for (i, waypoint) in path_order.into_iter().enumerate() {
        waypoint_distance_order.insert(waypoint, SLICABLE_PATH_ORDER[i..(i + number_of_waypoints)].try_into().unwrap());
    }
    return waypoint_distance_order;
}


fn get_distance(dist_hashmap: &DistHashmap, from: &str, to: &str ) -> i8 {
    dist_hashmap[from][to]
}


fn part1(input: &str) -> i64 {
    let dist_hashmap = get_dist_hashmap(PATH_ORDER);
    let mut last_waypoint: &str = "r";
    let mut distance: i64 = 0;
    for current_waypoint in input.graphemes(true) {
        distance += get_distance(
            &dist_hashmap,
            &*last_waypoint.to_string(),
            &*current_waypoint.to_string()
        ) as i64;
        last_waypoint = current_waypoint;
    }
    return distance
}

fn part2(input: &str) -> i64 {
    let dist_hashmap = get_dist_hashmap(PATH_ORDER);
    let distance_order = get_distance_order(PATH_ORDER);
    let mut last_waypoint: &str = "r";



}







fn main() {
    let input_example = fs::read_to_string("input/day02/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day02/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day02/part2.txt").expect("put your puzzle input in input/day01_example.txt");


    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
}
