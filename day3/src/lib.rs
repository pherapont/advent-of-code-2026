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

    pub fn search_squares(&self) -> u32 {
        let mut res: u32 = 0;
        let mut candidats: HashSet<usize> = HashSet::new();
        let mut tilted_candidats: HashSet<(usize, usize)> = HashSet::new();
        for (pos, &cell) in self.cells.iter().enumerate() {
            let row = pos / self.width;
            let end_of_row = (row + 1) * self.width - 1;
            let col = pos % self.width;
            if cell == Cell::Empty || pos == end_of_row {
                continue;
            }
            if pos == self.cells.len() - self.width {
                break;
            }
            candidats.clear();
            self.search_direct_candidats(&mut candidats, pos, end_of_row);
            for &candidat in &candidats {
                if self.has_direct_square_in(col, row, candidat) {
                    res = res + 1;
                }
            }
            tilted_candidats.clear();
            self.search_tilted_candidates(&mut tilted_candidats, pos, end_of_row);
            for &candidat in &tilted_candidats {
                if self.has_tilted_square_in(col, row, candidat) {
                    res = res + 1;
                }
            }
        }
        println!("res: {res}");
        res
    }

    // TODO write tests for <fn search_tilted_candidates>

    pub fn search_tilted_candidates(
        &self,
        candidats: &mut HashSet<(usize, usize)>,
        pos: usize,
        end_of_row: usize,
    ) {
        let row = pos % self.width;
        let last_row = self.cells.len() / self.width;
        for idx_row in (pos + 1)..=end_of_row {
            for idx_col in (row + 1)..=last_row {
                let Some(cell) = self.get(idx_row, idx_col) else {
                    continue;
                };
                if cell == Cell::Tree {
                    candidats.insert((idx_row, idx_col));
                }
            }
        }
    }

    fn has_tilted_square_in(&self, col: usize, row: usize, candidat: (usize, usize)) -> bool {
        todo!()
    }

    fn search_direct_candidats(
        &self,
        candidats: &mut HashSet<usize>,
        pos: usize,
        end_of_row: usize,
    ) {
        for idx in (pos + 1)..=end_of_row {
            if self.cells[idx] == Cell::Tree {
                candidats.insert(idx - pos);
            }
        }
        for idx in ((pos + self.width)..self.cells.len()).step_by(self.width) {
            if self.cells[idx] == Cell::Tree {
                candidats.insert((idx - pos) / self.width);
            }
        }
    }

    pub fn has_direct_square_in(&self, x0: usize, y0: usize, length: usize) -> bool {
        let Some(cell_01) = self.get(x0 + length, y0) else {
            return false;
        };
        let Some(cell_10) = self.get(x0, y0 + length) else {
            return false;
        };
        let Some(cell_11) = self.get(x0 + length, y0 + length) else {
            return false;
        };
        (cell_01 == Cell::Tree) && (cell_10 == Cell::Tree) && (cell_11 == Cell::Tree)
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
        assert!(forest.has_direct_square_in(0, 0, 4));
    }
    #[test]
    fn not_square_1() {
        let mut forest = Forest::new(5, 5, Cell::Empty);
        forest.set(0, 0, Cell::Tree);
        forest.set(0, 4, Cell::Tree);
        forest.set(4, 0, Cell::Tree);
        assert!(!forest.has_direct_square_in(0, 0, 5));
    }
    #[test]
    fn too_small_field_for_square_1() {
        let mut forest = Forest::new(4, 5, Cell::Empty);
        forest.set(0, 0, Cell::Tree);
        forest.set(0, 4, Cell::Tree);
        forest.set(3, 0, Cell::Tree);
        forest.set(3, 4, Cell::Tree);

        assert!(!forest.has_direct_square_in(0, 0, 5));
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
