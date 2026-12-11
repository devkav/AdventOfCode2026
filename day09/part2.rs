use std::collections::HashSet;

use utils::{coordinate_2d::Coordinate2D, grid_2d::Grid2D};

fn add_i32(a: usize, b: i32) -> usize {
    return (a as i32 + b) as usize;
}

fn same_axis(point_flow: [(i32, i32); 2]) -> bool {
    if !valid_flow(point_flow[0]) || !valid_flow(point_flow[1]) {
        println!("Invalid flow provided: {:?}", point_flow);
        panic!();
    }

    if point_flow[0] == point_flow[1]
        || point_flow[0] == (point_flow[1].0 * -1, point_flow[1].1 * -1)
    {
        return true;
    } else {
        return false;
    }
}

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

    if same_axis(point_flow) {
        if right || left {
            return '-';
        } else if up || down {
            return '|';
        }
    }

    if up && right {
        return 'F';
    } else if up && left {
        return '7';
    } else if down && right {
        return 'L';
    } else if down && left {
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

fn flows_into(point: Coordinate2D, neighbor: Coordinate2D, grid: &Grid2D<char>) -> bool {
    let neighbor_char = grid.get(neighbor.x, neighbor.y).unwrap();
    let neighbor_flows = flow(*neighbor_char);

    let x_diff: i32 = point.x as i32 - neighbor.x as i32;
    let y_diff: i32 = point.y as i32 - neighbor.y as i32;

    return neighbor_flows.contains(&(x_diff, y_diff));
}

fn flows_at_point(x: usize, y: usize, grid: &Grid2D<char>) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
    let mut flowing_in: Vec<(i32, i32)> = Vec::new();
    let mut can_flow: Vec<(i32, i32)> = Vec::new();

    for add_x in -1..2 {
        for add_y in -1..2 {
            // Use valid_flow to check if this is an orthogonal point
            if !valid_flow((add_x, add_y)) {
                continue;
            }

            let neighbor_x = add_i32(x, add_x);
            let neighbor_y = add_i32(y, add_y);
            let neighbor = grid.get(neighbor_x, neighbor_y);

            if neighbor == None {
                continue;
            } else if *neighbor.unwrap() == '.' {
                can_flow.push((add_x, add_y));
                continue;
            }

            if flows_into(
                Coordinate2D { x: x, y: y },
                Coordinate2D {
                    x: neighbor_x,
                    y: neighbor_y,
                },
                &grid,
            ) {
                can_flow.push((add_x, add_y));
                flowing_in.push((add_x, add_y));
            }
        }
    }

    return (flowing_in, can_flow);
}

fn assign_point(
    x: usize,
    y: usize,
    flowing_in: Vec<(i32, i32)>,
    can_flow: Vec<(i32, i32)>,
    grid: &mut Grid2D<char>,
) -> bool {
    let mut component_added = false;

    if can_flow.len() == 1 {
        grid.set(x, y, flow_to_char([can_flow[0], can_flow[0]]));
        component_added = true;
    } else if can_flow.len() == 2 {
        grid.set(x, y, flow_to_char([can_flow[0], can_flow[1]]));
        component_added = true;
    } else if flowing_in.len() == 2 {
        grid.set(x, y, flow_to_char([flowing_in[0], flowing_in[1]]));
        component_added = true;
    }

    return component_added;
}

fn clone_grid(grid: &Grid2D<char>) -> Grid2D<char> {
    let mut new_grid: Grid2D<char> = Grid2D::new(grid.height, grid.width, '.');

    for x in 0..grid.width {
        for y in 0..grid.height {
            new_grid.set(x, y, *grid.get(x, y).unwrap());
        }
    }
    return new_grid;
}

fn get_num_obstacles(grid: &Grid2D<char>) -> usize {
    let mut total = 0;

    for x in 0..grid.width {
        for y in 0..grid.height {
            if *grid.get(x, y).unwrap() == '#' {
                total += 1;
            }
        }
    }

    return total;
}

fn forms_loop(start: (usize, usize), grid: &Grid2D<char>, num_obstacles: usize) -> (bool, bool) {
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut current = start.clone();
    let mut steps_taken = 0;

    while current != start || steps_taken == 0 {
        visited.insert(current);

        let point = grid.get(current.0, current.1);

        if point == None {
            return (false, false);
        }

        let point = *point.unwrap();
        let flows = flow(point);
        let next_direction = flows.iter().find(|next_flow| -> bool {
            let next_x = add_i32(current.0, next_flow.0);
            let next_y = add_i32(current.1, next_flow.1);
            let valid_point = grid.get(next_x, next_y) != None;
            let has_visited = visited.contains(&(next_x, next_y));
            let is_start = steps_taken > 2 && next_x == start.0 && next_y == start.1;

            return valid_point && (!has_visited || is_start);
        });

        if next_direction == None {
            return (false, false);
        }

        let next_direction = next_direction.unwrap();
        current = (
            add_i32(current.0, next_direction.0),
            add_i32(current.1, next_direction.1),
        );
        steps_taken += 1;
    }

    return (
        true,
        visited.len() + num_obstacles == grid.height * grid.width,
    );
}

fn add_components(grid: &mut Grid2D<char>) {
    let mut component_added = true;

    while component_added {
        component_added = false;

        for x in 0..grid.width {
            for y in 0..grid.height {
                let point = *grid.get(x, y).unwrap();

                if point == '.' {
                    let (flowing_in, can_flow) = flows_at_point(x, y, grid);
                    component_added =
                        component_added || assign_point(x, y, flowing_in, can_flow, grid);
                }

                if !corner_point(point) && !trace(point) {
                    continue;
                }

                let flows = flow(point);

                for current_flow in flows {
                    let mut distance_traveled = 1;
                    let mut current_x = (x as i32 + current_flow.0) as usize;
                    let mut current_y = (y as i32 + current_flow.1) as usize;
                    let negative_flow = (current_flow.0 * -1, current_flow.1 * -1);
                    let mut still_flowing = true;

                    while still_flowing {
                        let point = grid.get(current_x, current_y);

                        if point == None || *point.unwrap() != '.' {
                            still_flowing = false;
                            continue;
                        }

                        let (flowing_in, can_flow) = flows_at_point(current_x, current_y, grid);
                        let mut flowing_in = flowing_in;
                        let mut can_flow = can_flow;

                        if distance_traveled == 1 {
                            if !can_flow.contains(&negative_flow) {
                                can_flow.push(negative_flow);
                            }

                            if !flowing_in.contains(&negative_flow) {
                                flowing_in.push(negative_flow);
                            }
                        }

                        if can_flow.len() == 0 {
                            still_flowing = false;
                            continue;
                        }

                        let current_component_added =
                            assign_point(current_x, current_y, flowing_in, can_flow, grid);

                        if current_component_added {
                            still_flowing = false;
                            component_added = true;
                        }

                        distance_traveled += 1;
                        current_x = add_i32(current_x, current_flow.0);
                        current_y = add_i32(current_y, current_flow.1);
                    }
                }
            }
        }
    }
}

fn backtrack(grid: Grid2D<char>, num_obstacles: usize) -> Option<Grid2D<char>> {
    let mut char_x: Option<usize> = None;
    let mut char_y: Option<usize> = None;

    for x in 0..grid.width {
        for y in 0..grid.height {
            let character = *grid.get(x, y).unwrap();

            if character != '.' {
                continue;
            }

            char_x = Some(x);
            char_y = Some(y);
            break;
        }
    }

    if char_x == None || char_y == None {
        if forms_loop((0, 0), &grid, num_obstacles).1 {
            return Some(grid);
        } else {
            return None;
        }
    }

    let x = char_x.unwrap();
    let y = char_y.unwrap();
    let (flowing_in, can_flow) = flows_at_point(x, y, &grid);

    if flowing_in.len() > 2 {
        return None;
    } else if flowing_in.len() == 2 {
        let mut new_grid = clone_grid(&grid);
        assign_point(x, y, flowing_in, can_flow, &mut new_grid);
        add_components(&mut new_grid);
        let (loops, is_solution) = forms_loop((x, y), &new_grid, num_obstacles);
        if loops && !is_solution {
            return None;
        }

        return backtrack(new_grid, num_obstacles);
    } else if flowing_in.len() == 1 {
        for flow in &can_flow {
            if flowing_in[0] == *flow {
                if !can_flow.contains(&(flow.0 * -1, flow.1 * -1)) {
                    continue;
                }
            }

            let new_char = flow_to_char([flowing_in[0], *flow]);
            let mut new_grid = clone_grid(&grid);
            new_grid.set(x, y, new_char);
            add_components(&mut new_grid);
            let (loops, is_solution) = forms_loop((x, y), &new_grid, num_obstacles);
            if loops && !is_solution {
                continue;
            }

            if let Some(solution) = backtrack(new_grid, num_obstacles) {
                return Some(solution);
            }
        }
    } else if can_flow.len() == 0 {
        return None;
    } else if can_flow.len() > 0 {
        for i in 0..can_flow.len() {
            for j in i..can_flow.len() {
                if i == j {
                    if !can_flow.contains(&(can_flow[i].0 * -1, can_flow[i].1 * -1)) {
                        continue;
                    }
                }

                let new_char = flow_to_char([can_flow[i], can_flow[j]]);
                let mut new_grid = clone_grid(&grid);
                new_grid.set(x, y, new_char);
                add_components(&mut new_grid);

                let (loops, is_solution) = forms_loop((x, y), &new_grid, num_obstacles);
                if loops && !is_solution {
                    continue;
                }

                if let Some(solution) = backtrack(new_grid, num_obstacles) {
                    return Some(solution);
                }
            }
        }
    } else {
        panic!();
    }

    return None;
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

    add_components(&mut grid);
    let num_obstacles = get_num_obstacles(&grid);
    let solution = backtrack(grid, num_obstacles).unwrap();

    let mut total = 0;

    for x in 0..side_length {
        for y in 0..side_length {
            let character = solution.get(x, y).unwrap();
            let position_factor = 1 + y + (x * 1000);
            total += char_to_time(*character) * position_factor;
        }
    }

    return total;
}
