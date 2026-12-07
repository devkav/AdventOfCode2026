use std::collections::{HashMap, HashSet};
use utils::coordinate_2d::Coordinate2D;

fn rotate_90(coordinate: Coordinate2D, side_length: usize) -> Coordinate2D {
    return Coordinate2D {
            x: (side_length - 1) - coordinate.y,
            y: coordinate.x
        };
}

pub fn run(input: &str) -> String {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut counter = 0;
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

    println!("Initial corner: {start_corner}");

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

        println!("\nNODE: {node}; conns: {}", node_connections.len());

        for connection in node_connections {
            if coordinates.contains_key(connection) {
                labeled_connections.push(*connection);
            } else {
                unlabeled_connections.push(*connection);
            }
        }

        if node_connections.len() == 2 {
            println!("corner {node}");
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

            println!("found coords {coordinate}");
            coordinates.insert(node, coordinate);
        } else if node_connections.len() == 3 && !coordinates.contains_key(&node) {
            // Skip for edge_a and edge_b
            println!("Inspecting edge: {node}");
            let labeled_edges: Vec<usize> = labeled_connections
                .iter()
                .copied()
                .filter(|connection| connections[&connection].len() <= 3)
                .collect();

            if labeled_edges.len() == 1 {
                println!("EDGE SCENARIO A");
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

                    println!("found coords (1) {coordinate}");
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

                    println!("found coords (2) {coordinate}");
                    println!(
                        "prev: {prev_labeled_edge} {prev_edge_coord}, conn: {labeled_edge} {connected_edge_coord}, x_diff: {x_diff}, y_diff: {y_diff}"
                    );
                    if coordinate.x == 0 && coordinate.y == 0
                        || coordinate.x > 10000
                        || coordinate.y > 100000
                    {
                        panic!();
                    }
                    coordinates.insert(node, coordinate);
                }
            } else if labeled_edges.len() == 2 {
                println!("EDGE SCENARIO B");
                //println!("2 labeled connections...");
                let a = labeled_edges[0];
                let b = labeled_edges[1];
                let a_coords = coordinates[&a];
                let b_coords = coordinates[&b];

                println!("{a_coords}, {b_coords}");

                let coordinate = if a_coords.x == b_coords.x {
                    let y_diff = b_coords.y as i32 - a_coords.y as i32;
                    let y: i32 = a_coords.y as i32 + (y_diff / 2);

                    println!("y_diff: {y_diff}");

                    Coordinate2D {
                        x: a_coords.x,
                        y: y as usize,
                    }
                } else {
                    let x_diff = b_coords.x as i32 - a_coords.x as i32;
                    let x: i32 = a_coords.x as i32 + (x_diff / 2);

                    println!("x_diff: {x_diff}");

                    Coordinate2D {
                        x: x as usize,
                        y: a_coords.y,
                    }
                };

                println!("{coordinate}");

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
                    let a_coords = coordinates[&a_id];

                    for j in i + 1..labeled_connections.len() {
                        let b_id = labeled_connections[j];
                        let b_coords = coordinates[&b_id];

                        let x_diff = a_coords.x as i32 - b_coords.x as i32;
                        let y_diff = a_coords.y as i32 - b_coords.y as i32;

                        if x_diff.abs() != 1 || y_diff.abs() != 1 {
                            println!(
                                "Diffs aren't the same, {} {}. Num conns: {}. {i}, {j}. Nodes: {a_id} ({a_coords}), {b_id} ({b_coords})",
                                x_diff.abs(),
                                y_diff.abs(),
                                labeled_connections.len()
                            );
                            continue;
                        }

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

                        println!(
                            "{}, {}",
                            b_labeled_neighbors.len(),
                            a_labeled_neighbors.len()
                        );
                        println!(
                            "{:?} ---- {:?}",
                            a_labeled_neighbors.clone(),
                            &b_labeled_neighbors
                        );
                        for neighbor in a_labeled_neighbors {
                            if b_labeled_neighbors.contains(&neighbor) {
                                println!("Found matching neighbor");
                                a = Some(a_id);
                                b = Some(b_id);
                                c = Some(neighbor);
                                break;
                            }
                        }
                    }

                    if a != None && b != None && c != None {
                        //println!("FOUND ALL ABC a: {:?} b: {:?} c: {:?}", a, b, c);
                        break;
                    }
                }
                //println!("Hello")
            }

            //println!("Abc search over");

            if a == None || b == None || c == None {
                //println!("Re-adding {node} to the queue");
                queue.push(node);
                continue;
            }

            println!("Found valid ABC");

            // We can determine position
            // TODO: ACTUALLY WE DONT HAVE ENOUGH INFO. THIS IS ONLY VALID IF A AND B SHARE A
            // LABELED NEIGHBOR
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

            println!("{a}: {a_coords}, {b}: {b_coords}, {c}: {c_coords}");

            let coordinate = if ax == cx {
                // take ay
                if bx == 1 && ay == 1 {
                    println!("---1,1 FOUND---");
                    counter += 1;
                }
                Coordinate2D { x: bx, y: ay }
            } else {
                // B and C have same X
                if ax == 1 && by == 1 {
                    println!("---1,1 FOUND---");
                    counter += 1;
                }
                Coordinate2D { x: ax, y: by }
            };

            if counter == 2 {
                panic!();
            }

            println!("GOT COORDINATE FOR {node}: {coordinate}");

            coordinates.insert(node, coordinate);
        }

        for connection in unlabeled_connections {
            if visited.contains(&connection) {
                continue;
            }

            //println!("Adding {connection} to the queue from node {node}");
            visited.insert(connection);
            queue.push(connection);
        }

        println!("{}", coordinates.keys().len());

        let mut all_coordinates: HashSet<Coordinate2D> = HashSet::new();
        for (_, coordinate) in &coordinates {
            if all_coordinates.contains(coordinate) {
                println!("FOUND DUPLICATE OF {coordinate}");
                println!("{:?}", coordinates);
                panic!();
            }

            all_coordinates.insert(coordinate.clone());
        }
    }

    for i in 1..10 {
        if !coordinates.contains_key(&i) {
            //println!("Missing {i}");
        }
    }

    println!(
        "{}, {}, {}",
        coordinates[&1], coordinates[&2], coordinates[&3]
    );

    let mut point_1_coords = coordinates[&1];
    let mut point_2_coords = coordinates[&2];
    let mut coordinates_2026 = coordinates[&2026];
    // let point_3_coords = coordinates[&3];

    let hardcoded_point_1 = hardcoded_coords[&1];
    let hardcoded_point_2 = hardcoded_coords[&2];


    println!("point 2 is {point_2_coords}");
    while point_2_coords.x + (hardcoded_point_1.x - point_1_coords.x) != hardcoded_point_2.x {
        // ROTATE 90
        point_1_coords = rotate_90(point_1_coords, side_length);
        point_2_coords = rotate_90(point_2_coords, side_length);
        coordinates_2026 = rotate_90(coordinates_2026, side_length);
    }



    let result = format!(
        "{},{}",
        coordinates_2026.x + (hardcoded_point_1.x - point_1_coords.x),
        coordinates_2026.y + (hardcoded_point_1.y - point_1_coords.y)
    );

    //println!("{:?}", coordinates);
    //println!("{}", coordinates.keys().len());

    return result;
}
