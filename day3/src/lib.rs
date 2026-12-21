use std::collections::HashSet;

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

    pub fn has_square_in(&self, x0: usize, y0: usize, length: usize) -> bool {
        let Some(cell_01) = self.get(x0 + length - 1, y0) else {
            return false;
        };
        let Some(cell_10) = self.get(x0, y0 + length - 1) else {
            return false;
        };
        let Some(cell_11) = self.get(x0 + length - 1, y0 + length - 1) else {
            return false;
        };
        (cell_01 == Cell::Tree) && (cell_10 == Cell::Tree) && (cell_11 == Cell::Tree)
    }

    // TODO организовать алгоритм поиска полей в одномерном массиве
    // которые соответствуют ряду и столбцу двумерного
    // Полученные результаты (длина стороны квадрата) сохранить
    // в HashSet чтобы избежать дублирования и соответственно
    // удвоения количества квадратов
    pub fn search_squares(&self) -> u32 {
        let mut candidats: HashSet<usize> = HashSet::new();
        for (pos, &cell) in self.cells.iter().enumerate() {
            if cell == Cell::Tree {
                candidats.clear();
                let row = pos / self.width;
                let end_of_row = (row + 1) * self.width;
                let col = pos % self.width;
                println!(
                    "Cell in row: {row}, column: {col}. End of row: {}",
                    end_of_row - 1
                );
            }
        }
        0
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
        assert!(forest.has_square_in(0, 0, 5));
    }
    #[test]
    fn not_square_1() {
        let mut forest = Forest::new(5, 5, Cell::Empty);
        forest.set(0, 0, Cell::Tree);
        forest.set(0, 4, Cell::Tree);
        forest.set(4, 0, Cell::Tree);
        assert!(!forest.has_square_in(0, 0, 5));
    }
    #[test]
    fn too_small_field_for_square_1() {
        let mut forest = Forest::new(4, 5, Cell::Empty);
        forest.set(0, 0, Cell::Tree);
        forest.set(0, 4, Cell::Tree);
        forest.set(3, 0, Cell::Tree);
        forest.set(3, 4, Cell::Tree);

        assert!(!forest.has_square_in(0, 0, 5));
    }

    // #.#.#
    // .....
    // #.#.#
    // .....
    // #.#.#
    #[test]
    fn search_5_squares() {
        let mut forest = Forest::new(5, 5, Cell::Empty);
        forest.set(0, 0, Cell::Tree);
        forest.set(0, 2, Cell::Tree);
        forest.set(0, 4, Cell::Tree);
        forest.set(2, 0, Cell::Tree);
        forest.set(2, 2, Cell::Tree);
        forest.set(2, 4, Cell::Tree);
        forest.set(4, 0, Cell::Tree);
        forest.set(4, 2, Cell::Tree);
        forest.set(4, 4, Cell::Tree);
        assert_eq!(forest.search_squares(), 5);
    }
}
