use std::collections::HashSet;

use day3::{Cell, Forest};

fn main() {
    let mut candidats: HashSet<(usize, usize)> = HashSet::new();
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
    println!("{candidats:?}");
    forest.search_tilted_candidates(&mut candidats, 0, 4);
    println!("{candidats:?}");
}

// #.#.#
// .....
// #.#.#
// .....
// #.#.#
