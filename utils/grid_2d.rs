use std::fmt;

pub struct Grid2D<T> {
    pub cells: Vec<Vec<T>>,
    pub height: usize,
    pub width: usize,
}

impl<T: Clone> Grid2D<T> {
    pub fn new(height: usize, width: usize, default: T) -> Self {
        let grid: Vec<Vec<T>> = (0..height).map(|_| vec![default.clone(); width]).collect();
        Self {
            cells: grid,
            height: height,
            width: width,
        }
    }

    pub fn set(&mut self, x: usize, y: usize, value: T) {
        self.cells[y][x] = value;
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        match &self.cells.get(y) {
            Some(row) => match row.get(x) {
                Some(value) => Some(value),
                None => None,
            },
            None => None,
        }
    }

    pub fn get_neighbors_ortho(&self, x: usize, y: usize) -> Vec<&T> {
        let mut neighbors: Vec<&T> = Vec::new();

        for add_x in -1..2 {
            if add_x == 0 || x as i32 + add_x < 0 {
                continue;
            }

            for add_y in -1..2 {
                if add_y == 0 || y as i32 + add_y < 0 {
                    continue;
                }

                if let Some(coordinate) =
                    self.get((x as i32 + add_x) as usize, (y as i32 + add_y) as usize)
                {
                    neighbors.push(coordinate);
                }

                println!("{add_x}, {add_y}");
            }
        }

        return neighbors;
    }
}

impl<T: fmt::Display> fmt::Display for Grid2D<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.cells {
            for cell in row {
                write!(f, "[{cell}]")?;
            }
            write!(f, "\n")?;
        }

        Ok(())
    }
}
