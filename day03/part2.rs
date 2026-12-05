use utils::{coordinate_2d::Coordinate2D, grid_2d::Grid2D};

pub fn run(input: &str) -> usize {
    let height = input.lines().count();
    let width = input.lines().next().unwrap().trim().len();

    let mut grid: Grid2D<bool> = Grid2D::new(height, width, false);
    let mut points: Vec<Coordinate2D> = Vec::new();

    for (y, line) in input.lines().enumerate() {
        let line = line.trim();

        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                grid.set(x, y, true);
                points.push(Coordinate2D { x, y });
            }
        }
    }

    let mut count: usize = 0;

    for start in &points {
        for end in &points {
            let start_x = start.x as i32;
            let start_y = start.y as i32;
            let end_x = end.x as i32;
            let end_y = end.y as i32;

            let x_diff: i32 = start_x - end_x;
            let y_diff: i32 = start_y - end_y;

            if x_diff == 0 && y_diff == 0 {
                continue;
            }

            if x_diff >= 0 || y_diff > 0 {
                continue;
            }

            let start_corner_x = start_x + y_diff;
            let start_corner_y = start_y - x_diff;
            let end_corner_x = start_corner_x - x_diff;
            let end_corner_y = start_corner_y - y_diff;

            if start_corner_x < 0 || start_corner_y < 0 || end_corner_x < 0 || end_corner_y < 0 {
                continue;
            }

            let start_corner_x = start_corner_x as usize;
            let start_corner_y = start_corner_y as usize;
            let end_corner_x = end_corner_x as usize;
            let end_corner_y = end_corner_y as usize;

            if grid.get(start_corner_x, start_corner_y) != Some(&true)
                || grid.get(end_corner_x, end_corner_y) != Some(&true)
            {
                continue;
            }

            count += 1;
        }
    }

    return count;
}
