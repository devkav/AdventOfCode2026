use std::collections::{HashMap, HashSet};
use utils::coordinate_2d::Coordinate2D;

fn rotate_90(coordinate: Coordinate2D, side_length: usize) -> Coordinate2D {
    return Coordinate2D {
        x: (side_length - 1) - coordinate.y,
        y: coordinate.x,
    };
}

pub fn run(input: &str) -> String {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    let hardcoded_coords: HashMap<usize, Coordinate2D> = HashMap::from([
        (1, Coordinate2D { x: 47, y: 30 }),
        (2, Coordinate2D { x: 29, y: 59 }),
        (3, Coordinate2D { x: 56, y: 35 }),
    ]);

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

    let mut start_corner: Option<usize> = None;

    for (node, neighbors) in &connections {
        if neighbors.len() == 2 {
            start_corner = Some(*node);
        }
    }

    let get_connected_edges = |node| -> Vec<usize> {
        let node_connections = &connections[&node];
        node_connections
            .iter()
            .copied()
            .filter(|connection| connections[&connection].len() == 3)
            .collect()
    };

    let num_nodes = &connections.keys().len();
    let side_length = (*num_nodes as f64).sqrt() as usize;
    let start_corner = start_corner.unwrap();
    let edges = get_connected_edges(start_corner);
    let edge_a = edges[0];
    let edge_b = edges[1];

    // Assign perimeter coordinates
    let mut coordinates: HashMap<usize, Coordinate2D> = HashMap::from([
        (start_corner, Coordinate2D { x: 0, y: 0 }),
        (edge_a, Coordinate2D { x: 1, y: 0 }),
        (edge_b, Coordinate2D { x: 0, y: 1 }),
    ]);
    let mut queue: Vec<usize> = vec![edge_a, edge_b];
    let mut visited: HashSet<usize> = HashSet::from([start_corner, edge_a, edge_b]);

    while queue.len() > 0 {
        let node = queue.remove(0);
        let node_connections = &connections[&node];
        let mut labeled_connections: Vec<usize> = Vec::new();
        let mut unlabeled_connections: Vec<usize> = Vec::new();

        for connection in node_connections {
            if coordinates.contains_key(connection) {
                labeled_connections.push(*connection);
            } else {
                unlabeled_connections.push(*connection);
            }
        }

        if node_connections.len() == 2 {
            let edge = labeled_connections[0];
            let edge_coordinates = coordinates[&edge];

            let coordinate = if edge_coordinates.x == 0 {
                Coordinate2D {
                    x: 0,
                    y: side_length - 1,
                }
            } else if edge_coordinates.y == 0 {
                Coordinate2D {
                    x: side_length - 1,
                    y: 0,
                }
            } else {
                Coordinate2D {
                    x: side_length - 1,
                    y: side_length - 1,
                }
            };

            coordinates.insert(node, coordinate);
        } else if node_connections.len() == 3 && !coordinates.contains_key(&node) {
            // Skip for edge_a and edge_b
            let labeled_edges: Vec<usize> = labeled_connections
                .iter()
                .copied()
                .filter(|connection| connections[&connection].len() <= 3)
                .collect();

            if labeled_edges.len() == 1 {
                let labeled_edge = labeled_edges[0];
                let connected_edge_coord = coordinates[&labeled_edge];
                let prev_labeled_edge = connections[&labeled_edge]
                    .iter()
                    .copied()
                    .find(|connection| {
                        coordinates.contains_key(connection) && connections[&connection].len() <= 3
                    })
                    .unwrap();

                let prev_edge_coord = coordinates[&prev_labeled_edge];

                let x = connected_edge_coord.x as i32;
                let y = connected_edge_coord.y as i32;
                let x_diff: i32 = x - (prev_edge_coord.x as i32);
                let y_diff: i32 = y - (prev_edge_coord.y as i32);

                // Connected to a corner
                if connections[&labeled_edge].len() == 2 {
                    let coordinate = if x_diff == 0 {
                        Coordinate2D {
                            x: (x + y_diff) as usize,
                            y: y as usize,
                        }
                    } else {
                        Coordinate2D {
                            x: x as usize,
                            y: (y + x_diff) as usize,
                        }
                    };

                    coordinates.insert(node, coordinate);
                } else {
                    let coordinate = if x_diff == 0 {
                        Coordinate2D {
                            x: x as usize,
                            y: (y + y_diff) as usize,
                        }
                    } else {
                        Coordinate2D {
                            x: (x + x_diff) as usize,
                            y: y as usize,
                        }
                    };

                    coordinates.insert(node, coordinate);
                }
            } else if labeled_edges.len() == 2 {
                let a = labeled_edges[0];
                let b = labeled_edges[1];
                let a_coords = coordinates[&a];
                let b_coords = coordinates[&b];

                let coordinate = if a_coords.x == b_coords.x {
                    let y_diff = b_coords.y as i32 - a_coords.y as i32;
                    let y: i32 = a_coords.y as i32 + (y_diff / 2);

                    Coordinate2D {
                        x: a_coords.x,
                        y: y as usize,
                    }
                } else {
                    let x_diff = b_coords.x as i32 - a_coords.x as i32;
                    let x: i32 = a_coords.x as i32 + (x_diff / 2);

                    Coordinate2D {
                        x: x as usize,
                        y: a_coords.y,
                    }
                };

                coordinates.insert(node, coordinate);
            } else {
                panic!("Found edge with 3 labeled connections.");
            }
        } else if node_connections.len() == 4 {
            // Check if I have 1 node above and 1 node to the side that have coordinates.
            // If not, add myself back to the queue
            let mut a: Option<usize> = None;
            let mut b: Option<usize> = None;
            let mut c: Option<usize> = None;

            if labeled_connections.len() >= 2 {
                for i in 0..labeled_connections.len() {
                    let a_id = labeled_connections[i];

                    for j in i + 1..labeled_connections.len() {
                        let b_id = labeled_connections[j];

                        let b_labeled_neighbors: HashSet<usize> = connections[&b_id]
                            .iter()
                            .cloned()
                            .filter(|neighbor| coordinates.contains_key(neighbor))
                            .collect();
                        let a_labeled_neighbors: Vec<usize> = connections[&a_id]
                            .iter()
                            .cloned()
                            .filter(|neighbor| coordinates.contains_key(neighbor))
                            .collect();

                        for neighbor in a_labeled_neighbors {
                            if b_labeled_neighbors.contains(&neighbor) {
                                a = Some(a_id);
                                b = Some(b_id);
                                c = Some(neighbor);
                                break;
                            }
                        }
                    }

                    if a != None && b != None && c != None {
                        break;
                    }
                }
            }

            if a == None || b == None || c == None {
                queue.push(node);
                continue;
            }

            let a = a.unwrap();
            let b = b.unwrap();
            let c = c.unwrap();
            let a_coords = coordinates[&a];
            let ax = a_coords.x;
            let ay = a_coords.y;
            let b_coords = coordinates[&b];
            let bx = b_coords.x;
            let by = b_coords.y;
            let c_coords = coordinates[&c];
            let cx = c_coords.x;

            let coordinate = if ax == cx {
                Coordinate2D { x: bx, y: ay }
            } else {
                Coordinate2D { x: ax, y: by }
            };

            coordinates.insert(node, coordinate);
        }

        for connection in unlabeled_connections {
            if visited.contains(&connection) {
                continue;
            }

            visited.insert(connection);
            queue.push(connection);
        }
    }

    let mut all_match = false;
    let mut num_rotations = 0;
    let mut coordinates_2026 = coordinates[&2026];

    while !all_match {
        let mut x_diff: Option<usize> = None;
        let mut y_diff: Option<usize> = None;

        all_match = true;
        for (id, coordinate) in &hardcoded_coords {
            let mut current_coordinate = coordinates[&id];

            for _ in 0..num_rotations {
                current_coordinate = rotate_90(current_coordinate, side_length);
            }

            if x_diff == None {
                x_diff = Some(coordinate.x - current_coordinate.x);
                y_diff = Some(coordinate.y - current_coordinate.y);
            }

            let x_diff = x_diff.unwrap_or(0);
            let y_diff = y_diff.unwrap_or(0);

            if current_coordinate.x + x_diff != coordinate.x
                || current_coordinate.y + y_diff != coordinate.y
            {
                all_match = false;
                break;
            }
        }

        if !all_match {
            num_rotations += 1;
        } else {
            for _ in 0..num_rotations {
                coordinates_2026 = rotate_90(coordinates_2026, side_length);
            }

            coordinates_2026.x += x_diff.unwrap();
            coordinates_2026.y += y_diff.unwrap();
        }

        if num_rotations > 5 {
            panic!();
        }
    }

    let result = format!("{},{}", coordinates_2026.x, coordinates_2026.y);

    return result;
}
