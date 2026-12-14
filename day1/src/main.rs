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
    // let top3 = &max_els[..max_els.len().min(3)];

    // let mut max_res = 1;
    // for (key, _) in top3 {
    //     let num: i32 = key.parse().expect("Can't parse key");
    //     max_res = max_res * num;
    // }
    // println!("Max result for_loop: {max_res}");

    let max_res: i64 = max_els
        .iter()
        .take(3)
        .filter_map(|(first, _)| first.parse::<i64>().ok())
        .product();
    println!("Max result product(): {max_res}");

    let min_bound = max_els.len() - 3;

    let min3 = &max_els[min_bound..];
    let mut min_res = 1;
    for (key, _) in min3 {
        let num: i64 = key.parse().expect("can't parse key");
        min_res = min_res * num;
    }
    println!("{min3:?}");
    println!("Min result: {min_res}");
    Ok(())
}
