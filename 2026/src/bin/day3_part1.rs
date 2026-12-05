use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/3

fn main() {
    let file = fs::File::open("./2026/input_files/day3_real.txt").unwrap();
    let mut reader = io::BufReader::new(file);

    let mut forest: Vec<Vec<char>> = Vec::new();

    for result_line in reader.lines() {
        let line = result_line.unwrap();
        forest.push(line.chars().collect());
    }

    let mut total = 0;

    for (ri, row) in forest.iter().enumerate() {
        let row_size = row.len();
        for (si, spot) in  row.iter().enumerate() {
            if *spot == '#' {
                for osi in (si+1)..row_size {
                    let other_spot = row[osi];
                    if other_spot == '#' {
                        let new_row = osi - si + ri;
                        println!("r1: {} | si: {} | osi: {} | distance: {}", ri, si, osi, new_row);
                        if  new_row < forest.len() && forest[new_row][si] == '#' && forest[new_row][osi] == '#' {
                            total += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Total: {}", total);
}