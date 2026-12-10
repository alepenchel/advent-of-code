use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/8

fn main() {
    let file = fs::File::open("./2026/input_files/day8_real.txt").unwrap();
    let mut reader = io::BufReader::new(file);

    let mut seed_line = String::new();
    let _ = reader.read_line(&mut seed_line);

    let mut start_line = String::new();
    let _ = reader.read_line(&mut start_line);

    let mut length_line= String::new();
    let _ = reader.read_line(&mut length_line);

    let seed = seed_line[6..].trim().to_string();
    let start_index = start_line[16..].trim().parse::<u64>().unwrap() - 1 + 100000000000000;
    let length = length_line[17..].trim().parse::<u64>().unwrap();

    let mut passwd = String::new();
    for i in start_index..start_index+length {
        passwd.push(find_index_value(i, &seed));
    }

    println!("Password: {}", passwd);
}

fn find_index_value(index: u64, seed: &str) -> char {
    let step = find_step(index, seed);

    // To find previous index with using same value (use one of them)
    // - line_size_before_current_step + step - index_to_add + step - 2
    // - line_size_after_current_step - index_to_add + step - 2
    let previous_index_same_value = step.2 - index + step.1 - 2;

    if previous_index_same_value > (seed.len() - 1) as u64 {
        return find_index_value(previous_index_same_value, seed);
    }

    seed.chars().nth(previous_index_same_value as usize).unwrap()
}

fn find_step(index: u64, seed: &str) -> (u64, u64, u64) {
    let mut step = 0u64;
    let mut length = seed.len() as u64;

    while length <= index {
        step += 1;
        length += step;
    }

    (index, step, length)
}


// Etapa | Index FROM        | Index TO
// 1	 | 0                 | 5
// 2	 | 2, 1              | 6, 7
// 3	 | 4, 3, 2           | 8, 9, 10
// 4	 | 6, 5, 4, 3        | 11, 12, 13, 14
// 5	 | 8, 7, 6, 5, 4     | 15, 16, 17, 18, 19
//
// Step 5:
//           11111
// 012345678901234
// abcdeacbedccaed
//     ^^^^^      vvvvv
// abcdeacbedccaedebcae
// 01234567891111111111
//           0123456789
//
// To find previous index with using same value use one of rules below
// - line_size_before_current_step + step - index_to_add + step - 2
// - line_size_after_current_step - index_to_add + step - 2
