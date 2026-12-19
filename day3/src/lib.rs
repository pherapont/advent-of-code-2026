use std::cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Tree,
}

#[derive(Debug)]
pub struct Forest {
    width: usize,
    hight: usize,
    cells: Vec<Cell>,
}

impl Forest {
    pub fn new(width: usize, hight: usize, default: Cell) -> Self {
        Self {
            width,
            hight,
            cells: vec![default; width * hight],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Cell> {
        if x < self.width && y < self.hight {
            Some(self.cells[y * self.width + x])
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.width && y < self.hight {
            self.cells[y * self.width + x] = cell;
        }
    }

    pub fn print(&self) {
        for (pos, &cell) in self.cells.iter().enumerate() {
            if (pos + 1) % self.width == 0 {
                if cell == Cell::Empty {
                    println!(".");
                } else {
                    println!("#");
                }
            } else {
                if cell == Cell::Empty {
                    print!(".");
                } else {
                    print!("#");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_square_1() {
        let mut forest = Forest::new(5, 5, Cell::Empty);
        forest.set(0, 0, Cell::Tree);
        forest.set(0, 4, Cell::Tree);
        forest.set(4, 0, Cell::Tree);
        forest.set(4, 4, Cell::Tree);
    }
}

// #...#
// .....
// .....
// .....
// #...#
