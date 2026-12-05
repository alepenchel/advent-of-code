use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/3

fn main() {
    let file = fs::File::open("./2026/input_files/day3_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut forest_matrix: Vec<Vec<char>> = Vec::new();
    let mut forest_vec: Vec<char> = Vec::new();

    for result_line in reader.lines() {
        let line = result_line.unwrap();
        forest_matrix.push(line.chars().collect());
        forest_vec.append(&mut line.chars().collect::<Vec<char>>());
    }

    let line_size = forest_matrix[0].len();
    let mut total = 0;

    // fsi = First Spot Index : To mark first tree found in square identification
    // ssi = Second Spot Index : To mark second tree found in square identification

    for (fsi, first_spot) in forest_vec.iter().enumerate() {
        if *first_spot == '#' {
            for ssi in (fsi + 1)..forest_vec.len() {
                let second_spot = forest_vec[ssi];
                if second_spot == '#' {
                    let first_spot_position = (fsi / line_size, fsi % line_size);
                    let second_spot_position = (ssi / line_size, ssi % line_size);

                    if first_spot_position.0 > second_spot_position.0 || first_spot_position.1 >= second_spot_position.1 {
                        continue;
                    }

                    let horizontal_distance = second_spot_position.1 - first_spot_position.1;
                    let vertical_distance = second_spot_position.0 - first_spot_position.0;

                    if  vertical_distance > second_spot_position.1  { continue; }
                    let third_spot_position = (second_spot_position.0 + horizontal_distance, second_spot_position.1 - vertical_distance);
                    if third_spot_position.0 >= forest_matrix.len() { continue; }
                    let third_spot = forest_matrix[third_spot_position.0][third_spot_position.1];

                    if  horizontal_distance > third_spot_position.1  { continue; }
                    let fourth_spot_position = (third_spot_position.0 - vertical_distance, third_spot_position.1 - horizontal_distance);
                    let fourth_spot = forest_matrix[fourth_spot_position.0][fourth_spot_position.1];

                    if  third_spot == '#' && fourth_spot == '#' {
                        total += 1;
                    }
                }
            }
        }
    }

    println!("Total: {}", total);
}