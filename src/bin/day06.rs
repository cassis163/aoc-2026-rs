use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

type NodesMap = HashMap<usize, HashSet<usize>>;

fn main() {
    let input = read_to_string("fixtures/day06/input.txt").expect("file to exist");
    let mut nodes_map = serialize(&input);
    let middle_node_id = solve(&mut nodes_map);
    println!("Middle node ID is {}", middle_node_id);
}

fn serialize<'a>(input: &'a String) -> NodesMap {
    let mut nodes_map: NodesMap = HashMap::new();
    input
        .trim()
        .lines()
        .for_each(|l| serialize_line_to_node(&mut nodes_map, l.trim()));
    nodes_map
}

fn serialize_line_to_node(nodes_map: &mut NodesMap, line: &str) {
    let (from_id_part, to_ids_part) = line
        .split_once("-")
        .expect("Line to contain valid relation.");
    let from_id = from_id_part
        .parse::<usize>()
        .expect("From ID to be a valid integer");
    let to_ids: HashSet<usize> = to_ids_part
        .split(",")
        .map(|t| t.parse().expect("To ID to be a valid integer"))
        .collect();
    // Set or update the from ID with neighbours
    nodes_map
        .entry(from_id)
        .or_default()
        .extend(&to_ids);
    // Now apply the other way around
    to_ids.iter().for_each(|i| {
        nodes_map.entry(*i).or_default().insert(from_id);
    });
}

fn solve(nodes_map: &mut NodesMap) -> usize {
    loop {
        peel(nodes_map);
        match nodes_map.len() {
            1 => return *nodes_map.keys().next().expect("One node to be found"),
            0 => panic!("No middle found"),
            _ => println!("Peeled off layer and retained {} nodes", nodes_map.len()),
        };
    }
}

fn peel(nodes_map: &mut NodesMap) {
    // Peel the nodes map
    nodes_map.retain(|_, v| v.len() == 4);
    // Remove IDs that no longer exist in map
    let valid_keys: HashSet<usize> = nodes_map.keys().cloned().collect();
    nodes_map.values_mut().for_each(|v| {
        v.retain(|x| valid_keys.contains(x));
    });
}
