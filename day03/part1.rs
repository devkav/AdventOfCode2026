use utils::grid_2d::Grid2D;

pub fn run(input: &str) -> usize {
    let height = input.lines().count();
    let width = input.lines().next().unwrap().trim().len();

    let mut grid: Grid2D<bool> = Grid2D::new(height, width, false);

    for (y, line) in input.lines().enumerate() {
        let line = line.trim();
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                grid.set(x, y, true);
            }
        }
    }

    let mut count: usize = 0;

    for (y, row) in grid.cells.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if cell != &true {
                continue;
            }
            
            let cells_remaining = row.len() - x;

            for i in 1..cells_remaining {
                let mut valid_corners = true;

                for j in 0..3 {
                    let current_x = if j % 2 == 0 {x + i} else {x};
                    let current_y = if j > 0 {y + i} else {y};

                    if grid.get(current_x, current_y) != Some(&true) {
                        valid_corners = false;
                        break;
                    }
                }

                if valid_corners {
                    count += 1;
                } else {
                }
            }
        }
    }

    return count;
}
