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

    for point in points {
        let x = point.x;
        let y = point.y;
        let cells_remaining = grid.width - x;

        for i in 1..cells_remaining {
            let mut valid_corners = true;

            for j in 0..3 {
                // Basically just check all 3 other corners without hardcoding
                let current_x = if j % 2 == 0 { x + i } else { x };
                let current_y = if j > 0 { y + i } else { y };

                if grid.get(current_x, current_y) != Some(&true) {
                    valid_corners = false;
                    break;
                }
            }

            if valid_corners {
                count += 1;
            }
        }
    }

    return count;
}
