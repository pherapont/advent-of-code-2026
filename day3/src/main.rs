use day3::{Cell, Forest};
use std::fs;
use std::io;

const FILE_NAME: &str = "data/test_input.txt";

fn main() -> io::Result<()> {
    let input = fs::read_to_string(FILE_NAME)?;
    let line_count = input.lines().count();
    let first_line_len = input.lines().next().map_or(0, |line| line.len());
    let mut forest = Forest::new(first_line_len, line_count, Cell::Empty);
    for (n_l, line) in input.lines().enumerate() {
        for (n_c, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                forest.set(n_c, n_l, Cell::Tree);
            }
        }
    }
    let res = forest.search_squares();
    println!("{res}");

    Ok(())
}
