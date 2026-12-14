use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

const FP: &str = "data/test_input.txt";

fn main() -> io::Result<()> {
    let file = File::open(FP)?;
    let reader = BufReader::new(file);
    let mut data = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let note = data.entry(line).or_insert(0);
        *note += 1;
    }

    println!("{data:?}");

    Ok(())
}
