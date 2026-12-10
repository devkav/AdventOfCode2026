use std::{cmp::max, collections::{HashMap, HashSet}};

use utils::grid_2d::Grid2D;

fn corner_point(point: char) -> bool {
    return point == 'F' || point == '7' || point == 'L' || point == 'J';
}

fn trace(point: char) -> bool {
    return point == '|' || point == '-';
}

fn flow(point: char) -> Vec<(i32, i32)> {
    if point == '.' || point == '#' {
        return vec![];
    } else if point == '|' {
        return vec![(0, 1), (0, -1)];
    } else if point == '-' {
        return vec![(1, 0), (-1, 0)];
    } else if point == 'F' {
        return vec![(1, 0), (0, 1)];
    } else if point == 'L' {
        return vec![(1, 0), (0, -1)];
    } else if point == 'J' {
        return vec![(-1, 0), (0, -1)];
    } else if point == '7' {
        return vec![(-1, 0), (0, 1)];
    } else {
        println!("Unrecognized char: {point}");
        panic!();
    }
}

fn valid_flow(point_flow: (i32, i32)) -> bool {
    let x = point_flow.0.abs();
    let y = point_flow.1.abs();
    return (x == 0 || x == 1) && (y == 0 || y == 1) && (x != y);
}

fn flow_to_char(point_flow: [(i32, i32); 2]) -> char {
    if !valid_flow(point_flow[0]) || !valid_flow(point_flow[1]) {
        println!("Invalid flow provided: {:?}", point_flow);
        panic!();
    }

    let up = point_flow.contains(&(0, 1));
    let down = point_flow.contains(&(0, -1));
    let right = point_flow.contains(&(1, 0));
    let left = point_flow.contains(&(-1, 0));

    if point_flow[0] == point_flow[1] || point_flow[0] == (point_flow[1].0 * -1, point_flow[1].1 * -1) {
        if right || left {
            return '-';
        } else if up || down {
            return '|';
        }
    }

    if up && right {
        println!("Up and right");
        return 'F';
    } else if up && left {
        println!("Up and left");
        return '7';
    } else if down && right {
        println!("Down and right");
        return 'L';
    } else if down && left {
        println!("Down and left");
        return 'J';
    } else {
        println!("Could not find match for given flow: {:?}", point_flow);
        panic!();
    }
}

fn char_to_time(character: char) -> usize {
    if character == '|' {
        return 2;
    } else if character == '-' {
        return 3;
    } else if character == 'F' {
        return 5;
    } else if character == '7' {
        return 7;
    } else if character == 'L' {
        return 11;
    } else if character == 'J' {
        return 13;
    } else {
        return 0;
    }
}

pub fn run(input: &str) -> usize {
    let side_length = input.lines().nth(0).unwrap().len();

    assert_eq!(side_length, input.lines().count());

    let mut grid: Grid2D<char> = Grid2D::new(side_length, side_length, '.');

    for (y, line) in input.lines().enumerate() {
        let line = line.trim();

        for (x, character) in line.chars().enumerate() {
            if character == '.' {
                continue;
            }

            grid.set(x, y, character);
        }
    }

    grid.set(0, 0, 'F');
    grid.set(0, side_length - 1, 'L');
    grid.set(side_length - 1, side_length - 1, 'J');
    grid.set(side_length - 1, 0, '7');
    let mut component_added = true;

    while component_added {
        component_added = false;
        println!("----- Goin again! -----");

        for x in 0..side_length {
            for y in 0..side_length {
                let point = grid.get(x, y).unwrap();

                if !corner_point(*point) && !trace(*point) {
                    continue;
                }

                let flows = flow(*point);
                println!("\nflowin' from {x}, {y}");

                for current_flow in flows {
                    println!("New flow: {:?}", current_flow);
                    let mut distance_traveled = 1;
                    let mut current_x = (x as i32 + current_flow.0) as usize;
                    let mut current_y = (y as i32 + current_flow.1) as usize;
                    let mut still_flowing = true;

                    while still_flowing {
                        let point = grid.get(current_x, current_y);

                        if point == None {
                            println!("Reached edge of grid");
                            still_flowing = false;
                            continue;
                        }

                        let point = point.unwrap();
                        let point_flows = flow(*point);
                        let negative_flow = (current_flow.0 * -1, current_flow.1 * -1);

                        let axis_a = (current_flow.1, current_flow.0);
                        let axis_b = (current_flow.1 * -1, current_flow.0 * -1);
                        let neighbor_a = grid.get((current_x as i32 + axis_a.0) as usize, (current_y as i32 + axis_a.1) as usize);
                        let neighbor_b = grid.get((current_x as i32 + axis_b.0) as usize, (current_y as i32 + axis_b.1) as usize);
                        let neighbor_a_flows = match neighbor_a {
                            Some(&neighbor) => flow(neighbor),
                            None => Vec::new()
                        };
                        let neighbor_b_flows = match neighbor_b {
                            Some(&neighbor) => flow(neighbor),
                            None => Vec::new()
                        };

                        let flowed_into = neighbor_a_flows.contains(&axis_b) || neighbor_b_flows.contains(&axis_a);

                        if flowed_into {
                            println!("{current_x}, {current_y} IS FLOWED INTO");
                        }

                        if point_flows.len() > 0 || *point == '#' {
                            current_x = (current_x as i32 - current_flow.0) as usize;
                            current_y = (current_y as i32 - current_flow.1) as usize;
                        }

                        if point_flows.len() > 0 || *point == '#' || flowed_into {
                            if point_flows.contains(&negative_flow) {
                                if distance_traveled == 2 {
                                    println!("Adding pipe at {current_x}, {current_y}");
                                    grid.set(current_x, current_y, flow_to_char([current_flow, current_flow]));
                                    component_added = true;
                                }

                                still_flowing = false;
                                continue;
                            }

                            println!("Found char that does not flow in the same way ({point})");
                            let other_axis_a = (current_flow.1, current_flow.0);
                            let other_axis_b = (current_flow.1 * -1, current_flow.0 * -1);
                            let mut flows_from: HashSet<(i32, i32)> = HashSet::new();

                            println!(
                                "OTEHR AXIS AND CURRENT: {:?}, {:?}, {current_x}, {current_y}",
                                other_axis_a, other_axis_b
                            );

                            if let Some(a) = grid.get(
                                (current_x as i32 + other_axis_a.0) as usize,
                                (current_y as i32 + other_axis_a.1) as usize,
                            ) {
                                println!("Found a");
                                let a_flows = flow(*a);
                                if a_flows.contains(&other_axis_b) || a_flows.len() == 0 {
                                    flows_from.insert(other_axis_a);
                                }
                            } else {
                                flows_from.insert(other_axis_b);
                            }

                            if let Some(b) = grid.get(
                                (current_x as i32 + other_axis_b.0) as usize,
                                (current_y as i32 + other_axis_b.1) as usize,
                            ) {
                                println!("Found b");
                                let b_flows = flow(*b);
                                if b_flows.contains(&other_axis_a) || b_flows.len() == 0 {
                                    println!("Inserting b");
                                    flows_from.insert(other_axis_b);
                                }
                            } else {
                                // Edge
                                flows_from.insert(other_axis_a);
                            }

                            if flows_from.len() != 1 {
                                println!("More than 1 flow coming in: {:?}", flows_from);
                                still_flowing = false;
                                continue;
                            }

                            println!(
                                "Found a corner. Flows: {:?} ---- current_flow: {:?}",
                                flows_from, current_flow
                            );

                            let corner_character = flow_to_char([*flows_from.iter().next().unwrap(), negative_flow]);
                            println!("{:?}, {:?}", flows_from, negative_flow);
                            println!("{current_x}, {current_y}");
                            grid.set(current_x, current_y, corner_character);
                            component_added = true;
                            still_flowing = false;
                            println!("Inserting corner {corner_character}");
                        }

                        distance_traveled += 1;
                        current_x = (current_x as i32 + current_flow.0) as usize;
                        current_y = (current_y as i32 + current_flow.1) as usize;
                    }
                }
            }
        }
        println!("COMPONENT ADDED: {component_added}");
    }

    let mut total = 0;

    println!("{grid}");

    for x in 0..side_length {
        for y in 0..side_length {
            let character = grid.get(x, y).unwrap();
            let position_factor = 1 + y + (x * 1000);
            total += char_to_time(*character) * position_factor;
        }
    }

    return total;
}
