use std::fs;
use std::collections;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;


const PATH_ORDER: [&str; 6] = ["r", "o", "y", "g", "b", "v"];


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


// Per waypoint: all waypoints sorted furthest-first, so part2 can take the first one still in the input.
fn get_distance_order<'a>(path_order: [&'a str; 6], dist_hashmap: &DistHashmap) -> HashMap<&'a str, [&'a str; 6]> {
    let mut waypoint_distance_order: HashMap<&str, [&str; 6]> = HashMap::new();
    for waypoint in path_order.into_iter() {
        let mut order = path_order;
        order.sort_by_key(|to| std::cmp::Reverse(get_distance(dist_hashmap, waypoint, to)));
        waypoint_distance_order.insert(waypoint, order);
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
    let distance_order = get_distance_order(PATH_ORDER, &dist_hashmap);
    let mut remaining: Vec<&str> = input.trim().graphemes(true).collect();
    if let Some(bad) = remaining.iter().find(|w| !PATH_ORDER.contains(*w)) {
        panic!("unknown waypoint {bad:?} in input");
    }
    let mut last_waypoint: &str = "r";
    let mut distance: i64 = 0;
    while !remaining.is_empty() {
        for candidate in distance_order[last_waypoint] {
            if let Some(pos) = remaining.iter().position(|w| *w == candidate) {
                remaining.swap_remove(pos);
                distance += get_distance(&dist_hashmap, last_waypoint, candidate) as i64;
                last_waypoint = candidate;
                break;
            }
        }
    }
    return distance
}


fn main() {
    let input_example = fs::read_to_string("input/day02/example.txt").expect("put your puzzle input in input/day01_example.txt");
    let input = fs::read_to_string("input/day02/part1.txt").expect("put your puzzle input in input/day01_example.txt");
    let input2 = fs::read_to_string("input/day02/part2.txt").expect("put your puzzle input in input/day01_example.txt");


    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2 Example: {}", part2(&input_example));
    println!("Part 2: {}", part2(&input2));
}
