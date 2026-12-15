use std::fs;

const FILE_NAME: &str = "data/input.txt";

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
        let diff = (*next as i32 - *current as i32).rem_euclid(6);
        if diff == 0 { 6 } else { diff }
    }
}

impl TryFrom<u8> for Points {
    type Error = (); //Можно вернуть String с описанием ошибки

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'r' | b'R' => Ok(Points::R),
            b'o' | b'O' => Ok(Points::O),
            b'y' | b'Y' => Ok(Points::Y),
            b'g' | b'G' => Ok(Points::G),
            b'b' | b'B' => Ok(Points::B),
            b'v' | b'V' => Ok(Points::V),
            _ => Err(()), // Любой другой символ это ошибка
        }
    }
}

fn main() {
    let programm = fs::read_to_string(FILE_NAME).expect("Can't read file.");
    let mut current = Points::R;
    let mut res = 0;
    for point in programm.trim().bytes() {
        let next = Points::try_from(point)
            .unwrap_or_else(|_| panic!("Неизвестный символ в файле: {}", point as char));
        res += Points::step(&current, &next);
        current = next;
    }
    println!("{res}")
}
