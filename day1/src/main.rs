use std::fs::File;
use std::io::{self, BufRead, BufReader};

const FP: &str = "data/test_input.txt";

fn main() -> io::Result<()> {
    let file = File::open(FP)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        println!("{line}");
    }

    Ok(())
}
