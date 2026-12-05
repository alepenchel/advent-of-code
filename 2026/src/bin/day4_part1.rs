use std::collections::HashSet;
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/4

fn main() {
    let file = fs::File::open("./2026/input_files/day4_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut total = 0;

    for result_line in reader.lines() {
        let line = result_line.unwrap();

        let mut chunk_size = line
            .chars()
            .filter(|c| *c != '?')
            .collect::<HashSet<_>>()
            .len();

        if chunk_size == 0 {
            total += 1;
            continue;
        }

        let barcode = line.chars().collect::<Vec<_>>();

        'try_chunk: loop {
            let mut instruction_chunk = barcode.get(..chunk_size).unwrap().to_vec();

            for barcode_chunk in barcode.chunks(chunk_size) {
                for i in 0..barcode_chunk.len() {
                    if !validate(&barcode_chunk, &mut instruction_chunk, i) {
                        chunk_size += 1;
                        continue 'try_chunk;
                    }
                }

            }

            total += chunk_size;
            break;
        }
    }

    println!("Total: {}", total);
}

fn validate(barcode_chunk: &[char], instruction_chunk: &mut [char], index: usize) -> bool {
    if barcode_chunk[index] != '?' && barcode_chunk[index] != instruction_chunk[index] {
        if instruction_chunk[index] == '?' {
            instruction_chunk[index] = barcode_chunk[index];
        } else {
            return false;
        }
    }
    true
}
