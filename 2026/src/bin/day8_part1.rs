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

    let mut seed = seed_line[6..].trim().to_string();
    let start = start_line[16..].trim().parse::<usize>().unwrap();
    let length = length_line[17..].trim().parse::<usize>().unwrap();

    let mut step = 1usize;
    while step < start {

        let to_add: String = seed[0..step].chars().rev().collect();
        seed.push_str(&to_add);
        seed.remove(0);

        step += 1;
    }

    let passwd = &seed[0..length];

    println!("Password: {}", passwd);
}