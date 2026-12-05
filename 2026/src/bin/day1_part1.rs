use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/1

fn main() {
    let file = fs::File::open("./2026/input_files/day1_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut id_count_map: HashMap<u64, u64> = HashMap::new();

    for result_line in reader.lines() {
        let line = result_line.unwrap();

        let key = line.parse::<u64>().unwrap();

        id_count_map.entry(key)
            .and_modify(|v| *v += 1)
            .or_insert(0);
    }

    let mut id_count_vec : Vec<(&u64, &u64)> = id_count_map.iter().collect();

    id_count_vec.sort_by_key(|id_count| Reverse(id_count.1));

    println!("Total: {}", id_count_vec[0].0 * id_count_vec[1].0 * id_count_vec[2].0);
}