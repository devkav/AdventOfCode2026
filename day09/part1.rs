use utils::grid_2d::Grid2D;

fn corner_point(point: char) -> bool {
    return point == 'F' || point == '7' || point == 'L' || point == 'J';
}

fn trace(point: char) -> bool {
    return point == '|' || point == '-';
}

fn flow(point: char) -> Vec<(i32, i32)> {
    if point == '.' {
        return vec![];
    } else if point == '|' {
        return vec![(0, 1), (0, -1)];
    } else if point == '-' {
        return vec![(1, 0), (-1, 0)];
    } else if point == 'F' {
        return vec![(0, -1), (1, 0)];
    } else if point == 'L' {
        return vec![(0, 1), (1, 0)];
    } else if point == 'J' {
        return vec![(0, 1), (0, -1)];
    } else if point == '7' {
        return vec![(0, -1), (0, -1)];
    } else {
        panic!();
    }
}

pub fn run(input: &str) -> usize {
    let side_length = input.lines().nth(0).unwrap().len();

    assert_eq!(side_length, input.lines().count());

    let mut grid: Grid2D<char>= Grid2D::new(side_length, side_length, '.');

    for (y, line) in input.lines().enumerate() {
        let line = line.trim();

        for (x, character) in line.chars().enumerate() {
            if character == '.' {
                continue;
            }

            grid.set(x, y, character);
        }
    }

    for x in 0..side_length {
        for y in 0..side_length {
            let point = grid.get(x, y).unwrap();

            if *point != '.' {
                continue;
            }


            let mut potential_corners = 0;
            let mut corner_char: Option<char> = None;

            let mut flows: Vec<(i32, i32)> = Vec::new();

            for add_y in -1..2 {
                if add_y == 0 {
                    continue;
                }

                let vertical_point = grid.get(x, (y as i32+ add_y) as usize);

                if vertical_point == None {
                    continue;
                }

                let vertical_point = *vertical_point.unwrap();
                let vertical_flow = vertical_point == '|';
                let neg_vertical_point = grid.get(x, (y as i32 - add_y) as usize);
                let neg_vertical_flow: bool = match neg_vertical_point {
                    Some(neg_point) => flow(*neg_point).iter().any(|coord| coord.1 == add_y),
                    None => false
                };

                for add_x in -1..2 {
                    if add_x == 0 {
                        continue;
                    }

                    let horizontal_point = grid.get((x as i32 + add_x) as usize, y);

                    if horizontal_point == None {
                        continue;
                    }

                    let horizontal_point = *horizontal_point.unwrap();
                    let horizontal_flow = horizontal_point == '-';
                    let neg_horizontal_point = grid.get((x as i32 - add_x) as usize, y);
                    let neg_horizontal_flow = match neg_horizontal_point {
                        Some(neg_point) => *neg_point != '|' && *neg_point != '.',
                        None => false
                    };

                    if true {
                        potential_corners += 1;
                        println!("{x}, {y} is a potential corner with {add_x}, {add_y}");

                        if add_x == 1 && add_y == 1 {
                            corner_char = Some('F');
                        } else if add_x == 1 && add_y == -1 {
                            corner_char = Some('L');
                        } else if add_x == -1 && add_y == 1 {
                            corner_char = Some('7');
                        } else if add_x == -1 && add_y == -1 {
                            corner_char = Some('J');
                        }
                    }
                }
            }

            if potential_corners == 1 && let Some(corner_char) = corner_char {
                println!("{x}, {y} has a definite corner");
                grid.set(x, y, corner_char);
            }
        }
    }

    println!("{grid}");

    grid.get_neighbors_ortho(0, 0);

    return 0;
}
