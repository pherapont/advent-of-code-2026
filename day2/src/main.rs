use std::{collections::HashMap, fs};

const FILE_NAME: &str = "data/input.txt";

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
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
    fn jump(current: &Points, prev: &Points) -> i32 {
        let diff = (*current as i32 - *prev as i32) + 6;
        println!("{diff}");
        diff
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
    // let res1 = cross_field(&programm);

    let res2 = optimal_programm(&programm);

    println!("res2: {res2}");
}

fn optimal_programm(programm: &str) -> i32 {
    // Массив на 6 элементов вместо HashMap (0 аллокаций в куче)
    let mut counts = [0i32; 6];

    for point in programm.trim().bytes() {
        let next = Points::try_from(point)
            .unwrap_or_else(|_| panic!("Неизвестный символ в файле: {}", point as char));
        counts[next as usize] += 1;
    }

    // Статический массив вместо vec![]
    const ORDER: [Points; 6] = [
        Points::R,
        Points::V,
        Points::B,
        Points::G,
        Points::Y,
        Points::O,
    ];

    let mut res = 0;
    let mut prev = Points::R;

    for command in ORDER {
        let count = counts[command as usize];
        if count == 0 {
            continue;
        }

        res += (count - 1) * 6;
        if command != Points::R {
            res += Points::jump(&command, &prev);
        }

        prev = command;
    }

    res
}

// fn optimal_programm(programm: String) -> i32 {
//     let mut commads_hash: HashMap<Points, i32> = HashMap::new();
//     let command_map = vec![
//         Points::R,
//         Points::V,
//         Points::B,
//         Points::G,
//         Points::Y,
//         Points::O,
//     ];
//
//     for point in programm.trim().bytes() {
//         let next = Points::try_from(point)
//             .unwrap_or_else(|_| panic!("Неизвестный символ в файле: {}", point as char));
//         let command = commads_hash.entry(next).or_insert(0);
//         *command += 1;
//     }
//
//     println!("{commads_hash:?}");
//
//     let mut res2 = 0;
//     let mut com_prev = Points::R;
//     for command in &command_map {
//         let num = commads_hash.get(command);
//         match num {
//             Some(num) => res2 += (num - 1) * 6,
//             None => continue,
//         }
//         if *command != Points::R {
//             res2 += Points::jump(command, &com_prev);
//         }
//
//         println!("Step: {command:?} -- res {res2}");
//
//         com_prev = *command;
//     }
//     res2
// }

// fn cross_field(programm: &String) -> i32 {
//     let mut current = Points::R;
//     let mut res = 0;
//     for point in programm.trim().bytes() {
//         let next = Points::try_from(point)
//             .unwrap_or_else(|_| panic!("Неизвестный символ в файле: {}", point as char));
//         res += Points::step(&current, &next);
//         current = next;
//     }
//     res
// }
