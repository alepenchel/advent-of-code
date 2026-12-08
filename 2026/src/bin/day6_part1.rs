use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/6

fn main() {
    let file = fs::File::open("./2026/input_files/day6_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut lights : HashMap<usize, HashSet<usize>> = HashMap::new();

    for result_line in reader.lines() {
        let line = result_line.unwrap();
        let mut parts = line.split("-");

        let main_light = parts.next().unwrap().parse::<usize>().unwrap();
        let connections = parts.next().unwrap();

        for connected_light in connections.split(",") {
            let cl = connected_light.parse::<usize>().unwrap();
            parse_connection(&mut lights, main_light, cl);
            parse_connection(&mut lights, cl, main_light);
        }
    }

    // Print for test
    // for (ml, cl) in &lights {
    //     let clt = cl.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",");
    //     println!("{} - {}", ml, clt);
    // }

    // let first_corner = lights.iter().find(|v| v.1.len() == 2).unwrap();
    let first_corner = lights.iter().filter(|v| v.1.len() == 2).next().unwrap();
    let mut first_connection = first_corner.1.iter();

    let row_connection = first_connection.next().unwrap();
    let column_connection = first_connection.next().unwrap();

    let row_size = 2 + find_corners(&lights, row_connection, first_corner.0);
    let column_size = 2 + find_corners(&lights, column_connection, first_corner.0);

    let center_index = (row_size / 2, column_size / 2);

    let mut matrix : Vec<Vec<Option<(&usize, &HashSet<usize>)>>> = vec![vec![None; center_index.1 + 1]; center_index.0 + 1];

    matrix[0][0] = Some(first_corner);
    matrix[1][0] = lights.get_key_value(row_connection);
    matrix[0][1] = lights.get_key_value(column_connection);

    if *matrix[0][0].unwrap().0 == 1 {
        println!("FOUND {}", 'A');
    }

    if *matrix[0][0].unwrap().0 == 1 {
        println!("FOUND {}", 'B');
    }

    if *matrix[0][0].unwrap().0 == 1 {
        println!("FOUND {}", 'C');
    }

    fill_edges(&lights, (1,0), (0,0), 'r', &mut matrix);
    fill_edges(&lights, (0,1), (0,0), 'c', &mut matrix);

    let mut middle_light = 0usize;
    for row in 0..matrix.len()-1 {
        for column in 1..matrix[row].len() {
            let intersection_light = matrix[row][column].unwrap().1
                .intersection(matrix[row+1][column-1].unwrap().1)
                .filter(|&v| *v != *matrix[row][column-1].unwrap().0)
                .next();
            matrix[row+1][column] = lights.get_key_value(intersection_light.unwrap());
            middle_light = *matrix[row+1][column].unwrap().0;
            if middle_light == 1 {
                println!("FOUND {}", middle_light);
            }
        }
    }

    println!("Total: {}", middle_light);
}

fn fill_edges<'a>(lights : &'a HashMap<usize, HashSet<usize>>, main_light_index: (usize, usize),
              previous_light_index: (usize, usize), sequence: char,
              matrix: &mut Vec<Vec<Option<(&'a usize, &'a HashSet<usize>)>>>) {
    if  main_light_index.0 + 1 == matrix.len() || main_light_index.1 + 1 == matrix[main_light_index.0].len() {
        return;
    }

    let main_light: (&usize, &HashSet<usize>) = matrix[main_light_index.0][main_light_index.1].unwrap();
    let previous_light: (&usize, &HashSet<usize>) = matrix[previous_light_index.0][previous_light_index.1].unwrap();

    for connected_light in main_light.1 {
        let connection_size = lights[connected_light].len();
        if connected_light == previous_light.0 || connection_size > 3 {
            continue;
        } else {
            let previous_light_index = main_light_index;
            let mut main_light_index = main_light_index;
            if sequence == 'r' {
                main_light_index = (main_light_index.0 + 1, main_light_index.1);
            } else {
                main_light_index = (main_light_index.0, main_light_index.1 + 1);
            }
            matrix[main_light_index.0][main_light_index.1] = lights.get_key_value(connected_light);

            if *matrix[main_light_index.0][main_light_index.1].unwrap().0 == 1 {
                println!("FOUND {}", 'D');
            }

            fill_edges(lights, main_light_index, previous_light_index, sequence, matrix);
        }
    }
}

fn find_corners(lights : &HashMap<usize, HashSet<usize>>, main_light: &usize, previous_light: &usize) -> usize {
    for connected_light in &lights[main_light] {
        let connection_size = lights[connected_light].len();
       if *connected_light == *previous_light || connection_size > 3 {
           continue;
       } else if connection_size == 2 {
           return 1;
       } else {
            return 1 + find_corners(lights, connected_light, main_light);
        }
    }
    0
}

fn parse_connection(lights: &mut HashMap<usize, HashSet<usize>>, main_light: usize, connected_ligth: usize) {
    lights.entry(main_light).or_default().insert(connected_ligth);
}