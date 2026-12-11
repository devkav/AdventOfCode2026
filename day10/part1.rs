use std::collections::{HashMap, HashSet};

use utils::{coordinate_2d::Coordinate2D, grid_2d::Grid2D};

pub fn shortest_path(from: &Coordinate2D, to: &Coordinate2D, grid: &Grid2D<char>) -> Option<usize> {
    let mut distances: HashMap<Coordinate2D, Option<usize>> = HashMap::new();

    for x in 0..grid.width {
        for y in 0..grid.height {
            distances.insert(
                Coordinate2D { x, y },
                if x == from.x && y == from.y {
                    Some(0)
                } else {
                    None
                },
            );
        }
    }

    let mut queue = vec![from.clone()];
    let mut visited: HashSet<Coordinate2D> = HashSet::new();

    while queue.len() > 0 && distances.get(to) != None {
        let current = queue.remove(0);
        let current_distance = distances.get(&current).unwrap().unwrap();
        let mut neighbors: Vec<Coordinate2D> = Vec::new();

        for x in -1..2 {
            for y in -1..2 {
                if (x == 0 || y == 0) && x != y {
                    let neighbor = Coordinate2D {
                        x: (current.x as i32 + x) as usize,
                        y: (current.y as i32 + y) as usize,
                    };

                    let character = grid.get(neighbor.x, neighbor.y);

                    if character == None {
                        continue;
                    }

                    let character = *character.unwrap();

                    if character == '.' || character == 'S' {
                        neighbors.push(neighbor);
                    }
                }
            }
        }

        for neighbor in neighbors {
            let neighbor_distance = distances.get(&neighbor).unwrap();

            if *neighbor_distance == None || neighbor_distance.unwrap() > current_distance + 1 {
                distances.insert(neighbor, Some(current_distance + 1));
            }

            if !visited.contains(&neighbor) {
                visited.insert(neighbor);
                queue.push(neighbor.clone());
            }
        }
    }

    return *distances.get(to).unwrap();
}

pub fn run(input: &str) -> usize {
    let mut all_shelters: HashMap<usize, Vec<Coordinate2D>> = HashMap::new();
    let mut all_robots: HashMap<usize, Vec<Coordinate2D>> = HashMap::new();

    let mut regions: Vec<Grid2D<char>> = Vec::new();
    let mut height_counter = 0;
    let mut width: Option<usize> = None;

    for line in input.lines() {
        let line = line.trim();
        height_counter += 1;

        if width == None {
            width = Some(line.len());
        }

        if line.len() == 0 {
            let height = height_counter - 1;

            let region = regions.len();
            regions.push(Grid2D::new(height, width.unwrap(), '.'));
            all_robots.insert(region, Vec::new());
            all_shelters.insert(region, Vec::new());

            height_counter = 0;
            width = None;
        }
    }

    let height = height_counter;
    regions.push(Grid2D::new(height, width.unwrap(), '.'));


    let mut region = 0;
    let mut y = 0;

    for line in input.lines() {
        let line = line.trim();

        if line.len() == 0 {
            y = 0;
            region += 1;
            continue;
        }

        for (x, value) in line.chars().enumerate() {
            let grid = &mut regions[region];
            grid.set(x, y, value);

            if value == '@' {
                all_robots
                    .entry(region)
                    .or_default()
                    .push(Coordinate2D { x, y });
            } else if value == 'S' {
                all_shelters
                    .entry(region)
                    .or_default()
                    .push(Coordinate2D { x, y });
            }
        }

        y += 1;
    }

    let mut total = 1;

    for region in 0..regions.len() {
        let grid = &regions[region];
        let shelters = all_shelters.get(&region).unwrap();
        let robots = all_robots.get(&region).unwrap();
        let mut total_moves = 0;

        for robot in robots {
            let mut shortest_distance: Option<usize> = None;

            for shelter in shelters {
                let distance = shortest_path(&robot, &shelter, &grid);

                if distance != None {
                    let distance = distance.unwrap();

                    if shortest_distance == None || shortest_distance.unwrap() > distance {
                        shortest_distance = Some(distance);
                    }
                }
            }

            total_moves += shortest_distance.unwrap();
        }

        total *= total_moves;
    }

    return total;
}
