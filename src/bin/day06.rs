use std::collections::HashMap;
use std::fs;


fn parse_edges(input: &str) -> HashMap<i64, Vec<i64>> {
    let mut edges: HashMap<i64, Vec<i64>> = HashMap::new();
    for line in input.lines() {
        let (from, tos) = line.split_once('-').unwrap();
        let from: i64 = from.parse().unwrap();
        for to in tos.split(',') {
            let to: i64 = to.parse().unwrap();
            edges.entry(from).or_default().push(to);
            edges.entry(to).or_default().push(from);
        }
    }
    edges
}


fn part1(input_edges: &str) -> i64 {
    let edges = parse_edges(input_edges);
    // node ids are not contiguous, so the grid size comes from the node count
    let side_length = edges.len().isqrt();
    let mut border_numbers: [i64; 3] = [0, 0, 0];
    // we can start with any node that is in a corner
    let (&start_node, _) = edges
        .iter()
        .find(|(_, neighbours)| neighbours.len() == 2)
        .expect("input has no corner node");
    border_numbers[1] = start_node;
    border_numbers[2] = edges[&start_node][0];
    border_numbers[0] = edges[&start_node][1];

    for _ in 0..side_length / 2 {
        let edge_from: &Vec<i64> = &edges[&border_numbers[0]];
        let edge_to: &Vec<i64> = &edges[&border_numbers[2]];
        let common_node = edge_from.iter().find( | &&node | edge_to.contains(&node) &&  node != border_numbers[1]).unwrap();
        border_numbers[1] = *common_node;
        let mut remaining_nodes = edges[common_node]
            .iter()
            .copied()
            .filter(|&node| node != border_numbers[0] && node != border_numbers[2]);
        let next_from = remaining_nodes.next().expect("border node has no next 'from' neighbour");
        let next_to = remaining_nodes.next().expect("border node has no next 'to' neighbour");
        border_numbers[0] = next_from;
        border_numbers[2] = next_to;
    }

    return border_numbers[1];
}


fn part2(input_edges: &str) -> i64 {
    let edges = parse_edges(input_edges);
    // node ids are not contiguous, so the grid size comes from the node count
    let side_length = edges.len().isqrt();
    let mut matrix: Vec<Vec<i64>> = vec![vec![0; side_length]; side_length];
    // we can start with any node that is in a corner
    let (&start_node, _) = edges
        .iter()
        .find(|(_, neighbours)| neighbours.len() == 2)
        .expect("input has no corner node");

    matrix[0][0] = start_node;
    matrix[0][1] = edges[&start_node][1];
    matrix[1][0] = edges[&start_node][0];

    for i 

    return 0
}


fn main() {
    let input_example = fs::read_to_string("input/day06/example.txt").expect("put your puzzle input in input/day06/example.txt");
    let input = fs::read_to_string("input/day06/part1.txt").expect("put your puzzle input in input/day06/part1.txt");
    let input2 = fs::read_to_string("input/day06/part2.txt").expect("put your puzzle input in input/day06/part2.txt");

    println!("Part Example: {}", part1(&input_example));
    println!("Part 1: {}", part1(&input));
    println!("Part 2 Example: {}", part2(&input_example));
    println!("Part 2: {}", part2(&input2));
}
