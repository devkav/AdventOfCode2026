use std::collections::{HashMap, HashSet};

pub fn run(input: &str) -> usize {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

    let mut insert_connection = |node: usize, connection: usize| {
        connections
            .entry(node)
            .or_insert(Vec::new())
            .push(connection);
    };

    for line in input.lines() {
        let line = line.trim();
        let tokens: Vec<&str> = line.split("-").collect();
        let node: usize = tokens[0].parse().unwrap();
        let node_connections: Vec<usize> = tokens[1]
            .split(",")
            .map(|connection| connection.parse().unwrap())
            .collect();

        for connection in node_connections {
            insert_connection(node, connection);
            insert_connection(connection, node);
        }
    }

    let mut corners: Vec<usize> = Vec::new();

    for (node, neighbors) in &connections {
        if neighbors.len() == 2 {
            corners.push(node.clone());
        }
    }

    let num_nodes = &connections.keys().len();
    let side_length = (num_nodes.clone() as f64).sqrt() as usize;
    let mut matches: HashMap<usize, HashSet<usize>> = HashMap::new();

    for corner in &corners {
        let distance_to_middle = side_length - 1;
        let mut distances: HashMap<usize, usize> = HashMap::from([(corner.clone(), 0)]);
        let mut queue: Vec<usize> = vec![corner.clone()];
        let mut visited: HashSet<usize> = HashSet::from([corner.clone()]);

        while queue.len() > 0 {
            let node = queue.remove(0); // NECESSARY to remove from front! Otherwise we will not get shortest path to a given node
            let node_distance = distances[&node];

            if node_distance == distance_to_middle {
                matches
                    .entry(corner.clone())
                    .or_insert(HashSet::new())
                    .insert(node);
                continue;
            }

            for neighbor in &connections[&node] {
                if !visited.contains(&neighbor) {
                    visited.insert(neighbor.clone());
                    queue.push(neighbor.clone());
                    distances.insert(neighbor.clone(), node_distance + 1);
                }
            }
        }
    }

    let first_corner = matches.keys().nth(0).unwrap();
    let mut middle: Option<usize> = None;

    for node in &matches[first_corner] {
        let mut in_all_sets = true;

        for (_corner, match_set) in &matches {
            if !match_set.contains(node) {
                in_all_sets = false;
                break;
            }
        }

        if in_all_sets {
            middle = Some(node.clone());
            break;
        }
    }

    return middle.unwrap();
}
