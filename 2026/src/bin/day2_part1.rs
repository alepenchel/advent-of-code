use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/2

fn main() {
    let file = fs::File::open("./2026/input_files/day2_real.txt").unwrap();
    let mut reader = io::BufReader::new(file);

    let waypoints = ['r','o','y','g','b','v'];

    let mut program = String::new();
    let _ = reader.read_line(&mut program);
    let mut program_iter = program.chars();

    let mut total = 0;
    let mut count = -1;

    let mut waypoint_to_go = program_iter.next().unwrap();

    for waypoint in waypoints.iter().cycle() {
        count += 1;

        if count == 0 {
            continue;
        }

        if waypoint_to_go == *waypoint {
            total = count;
            if let Some(next_to_go) = program_iter.next() {
                waypoint_to_go = next_to_go;
            } else {
                break;
            }
        }
    }

    println!("Total: {}", total);
}