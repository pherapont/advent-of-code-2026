use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

const FP: &str = "data/input.txt";

fn main() -> io::Result<()> {
    let file = File::open(FP)?;
    let reader = BufReader::new(file);
    let mut data = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let note = data.entry(line).or_insert(0);
        *note += 1;
    }

    let mut max_els: Vec<_> = data.iter().collect();
    max_els.sort_by(|a, b| b.1.cmp(a.1));
    let top3 = &max_els[..max_els.len().min(3)];
    let mut res = 1;
    for (key, _) in top3 {
        let num: i32 = key.parse().expect("Can't parse key");
        res = res * num;
    }

    println!("{res}");
    Ok(())
}
