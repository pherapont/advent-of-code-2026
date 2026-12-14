use std::fs;

const FILE_NAME: &str = "data/test_input.txt";

#[derive(Copy, Clone, PartialEq)]
enum Points {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl Points {
    fn step(current: &Points, next: &Points) -> i32 {
        let diff = (*current as i32 - *next as i32).rem_euclid(6);
        if diff == 0 { 6 } else { diff }
    }
}

fn main() {
    let programm = fs::read_to_string(FILE_NAME).expect("Can't read file.");
    let current = Points::R;
    let mut res = 0;
    for point in programm.bytes() {
        let next = match point {
            b'r' => Points::R,
            b'o' => Points::O,
            b'y' => Points::Y,
            b'g' => Points::G,
            b'b' => Points::B,
            b'v' => Points::V,
            // TODO доработка последний строки enum, обработка возможной ошибки
            _ => Points::B,
        };
        res += Points::step(&current, &next);
    }
    println!("{res}");
}
