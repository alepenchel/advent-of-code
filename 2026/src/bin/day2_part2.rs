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
    let  rearranged_program= rearrange(&program);
    let mut rearranged_program_iter = rearranged_program.chars();

    let mut total = 0;
    let mut count = -1;

    let mut waypoint_to_go = rearranged_program_iter.next().unwrap();

    for waypoint in waypoints.iter().cycle() {
        count += 1;

        if count == 0 {
            continue;
        }

        if waypoint_to_go == *waypoint {
            total = count;
            if let Some(next_to_go) = rearranged_program_iter.next() {
                waypoint_to_go = next_to_go;
            } else {
                break;
            }
        }
    }

    println!("Total: {}", total);
}

fn rearrange(program : &String) -> String {
    let mut r = String::new();
    let mut o = String::new();
    let mut y = String::new();
    let mut g = String::new();
    let mut b = String::new();
    let mut v = String::new();

    for elt in program.chars() {
        match elt {
            'r' => r.push(elt),
            'o' => o.push(elt),
            'y' => y.push(elt),
            'g' => g.push(elt),
            'b' => b.push(elt),
            'v' => v.push(elt),
            _   => println!("Invalid char."),
        }
    }

    r.push_str(&v);
    r.push_str(&b);
    r.push_str(&g);
    r.push_str(&y);
    r.push_str(&o);

    r
}