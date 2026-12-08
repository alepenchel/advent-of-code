use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/6

//--TEST--
// const REF_ID_1: (usize, usize) = (11usize, 20usize);
// const REF_ID_2: (usize, usize) = (10usize, 22usize);
// const REF_ID_3: (usize, usize) = (12usize, 20usize);
// const TO_FIND: usize = 7usize;

//--REAL--
const REF_ID_1: (usize, usize) = (47usize, 30usize);
const REF_ID_2: (usize, usize) = (29usize, 59usize);
const REF_ID_3: (usize, usize) = (56usize, 35usize);
const TO_FIND: usize = 2026usize;


fn main() {
    let file = fs::File::open("./2026/input_files/day6_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut lights: HashMap<usize, HashSet<usize>> = HashMap::new();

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

    // let first_corner = lights.iter().find(|v| v.1.len() == 2).unwrap();
    let first_corner = lights.iter().filter(|v| v.1.len() == 2).next().unwrap();
    let mut first_connection = first_corner.1.iter();

    let mut side_1_connection = first_connection.next().unwrap();
    let mut side_2_connection = first_connection.next().unwrap();

    let mut side_1_size = 2 + find_corners(&lights, side_1_connection, first_corner.0);
    let mut side_2_size = 2 + find_corners(&lights, side_2_connection, first_corner.0);

    'gen_matrix_loop: for _ in 0..2 {
        let mut matrix: Vec<Vec<Option<(&usize, &HashSet<usize>)>>> =
            vec![vec![None; side_2_size]; side_1_size];

        matrix[0][0] = Some(first_corner);
        matrix[1][0] = lights.get_key_value(side_1_connection);
        matrix[0][1] = lights.get_key_value(side_2_connection);

        let mut ids_founded = (
            (0usize, 0usize, 0usize),
            (0usize, 0usize, 0usize),
            (0usize, 0usize, 0usize),
            (0usize, 0usize, 0usize),
        );

        has_found_id((*matrix[0][0].unwrap().0, 0, 0), &mut ids_founded);
        has_found_id((*matrix[1][0].unwrap().0, 1, 0), &mut ids_founded);
        has_found_id((*matrix[0][1].unwrap().0, 0, 1), &mut ids_founded);

        fill_matrix(&lights, &mut matrix, &mut ids_founded);

        for _ in 0..4 {
            // Print for test
            // println!("ID {} in position {},{}", ids_founded.0.0, ids_founded.0.1, ids_founded.0.2);
            // println!("ID {} in position {},{}", ids_founded.1.0, ids_founded.1.1, ids_founded.1.2);
            // println!("ID {} in position {},{}", ids_founded.2.0, ids_founded.2.1, ids_founded.2.2);
            // println!("ID {} in position {},{}", ids_founded.3.0, ids_founded.3.1, ids_founded.3.2);
            //
            // for (index, row) in matrix.iter().enumerate() {
            //     for column in row {
            //         print!("{}", column.unwrap().0);
            //     }
            //     println!();
            // }

            if ids_founded.0.1 > REF_ID_1.0 || ids_founded.0.2 > REF_ID_1.1 { continue; }

            let row_diff = REF_ID_1.0 - ids_founded.0.1;
            let column_diff = REF_ID_1.1 - ids_founded.0.2;

            if ids_founded.1.1 + row_diff == REF_ID_2.0 && ids_founded.1.2 + column_diff == REF_ID_2.1
                && ids_founded.2.1 + row_diff == REF_ID_3.0 && ids_founded.2.2 + column_diff == REF_ID_3.1 {
                println!("Coordinates: {},{}", ids_founded.3.1 + row_diff, ids_founded.3.2 + column_diff);
                break 'gen_matrix_loop;
            }
            println!();

            rotate_matrix_in_90d(&mut matrix, &mut ids_founded);
        }

        let side_temp = side_1_connection;
        side_1_connection = side_2_connection;
        side_2_connection = side_temp;

        let side_size_temp = side_1_size;
        side_1_size = side_2_size;
        side_2_size = side_size_temp;
    }
}

fn rotate_matrix_in_90d(
    matrix: &mut Vec<Vec<Option<(&usize, &HashSet<usize>)>>>,
    ids_founded: &mut (
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
    ),
) {
    let matrix_size = matrix.len();

    for i in 0..matrix_size {
        for j in (i + 1)..matrix_size {
            let temp = matrix[i][j];
            matrix[i][j] = matrix[j][i];
            matrix[j][i] = temp;
        }
    }

    for (ri, row) in matrix.iter_mut().enumerate() {
        row.reverse();
        for (ci, column) in row.iter().enumerate() {
            has_found_id( (*column.unwrap().0, ri, ci), ids_founded);
        }
    }
}

fn has_found_id(
    ligth_id_position: (usize, usize, usize),
    ids_founded: &mut (
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
    ),
) {
    if ligth_id_position.0 == 1 {
        ids_founded.0 = ligth_id_position;
    } else if ligth_id_position.0 == 2 {
        ids_founded.1 = ligth_id_position;
    } else if ligth_id_position.0 == 3 {
        ids_founded.2 = ligth_id_position;
    } else if ligth_id_position.0 == TO_FIND {
        ids_founded.3 = ligth_id_position;
    }
}

fn fill_matrix<'a>(
    lights: &'a HashMap<usize, HashSet<usize>>,
    matrix: &mut Vec<Vec<Option<(&'a usize, &'a HashSet<usize>)>>>,
    ids_founded: &mut (
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
    ),
) {
    fill_edges(&lights, (1, 0), (0, 0), 'r', matrix, ids_founded);
    fill_edges(&lights, (0, 1), (0, 0), 'c', matrix, ids_founded);

    for row in 0..matrix.len() - 1 {
        for column in 1..matrix[row].len() {
            let intersection_light = matrix[row][column]
                .unwrap()
                .1
                .intersection(matrix[row + 1][column - 1].unwrap().1)
                .filter(|&v| *v != *matrix[row][column - 1].unwrap().0)
                .next();
            matrix[row + 1][column] = lights.get_key_value(intersection_light.unwrap());
            has_found_id(
                (*matrix[row + 1][column].unwrap().0, row + 1, column),
                ids_founded,
            );
        }
    }
}

fn fill_edges<'a>(
    lights: &'a HashMap<usize, HashSet<usize>>,
    main_light_index: (usize, usize),
    previous_light_index: (usize, usize),
    sequence: char,
    matrix: &mut Vec<Vec<Option<(&'a usize, &'a HashSet<usize>)>>>,
    ids_founded: &mut (
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
        (usize, usize, usize),
    ),
) {
    if main_light_index.0 + 1 == matrix.len()
        || main_light_index.1 + 1 == matrix[main_light_index.0].len()
    {
        return;
    }

    let main_light: (&usize, &HashSet<usize>) =
        matrix[main_light_index.0][main_light_index.1].unwrap();
    let previous_light: (&usize, &HashSet<usize>) =
        matrix[previous_light_index.0][previous_light_index.1].unwrap();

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

            has_found_id(
                (
                    *matrix[main_light_index.0][main_light_index.1].unwrap().0,
                    main_light_index.0,
                    main_light_index.1,
                ),
                ids_founded,
            );

            fill_edges(
                lights,
                main_light_index,
                previous_light_index,
                sequence,
                matrix,
                ids_founded,
            );
        }
    }
}

fn find_corners(
    lights: &HashMap<usize, HashSet<usize>>,
    main_light: &usize,
    previous_light: &usize,
) -> usize {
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

fn parse_connection(
    lights: &mut HashMap<usize, HashSet<usize>>,
    main_light: usize,
    connected_ligth: usize,
) {
    lights
        .entry(main_light)
        .or_default()
        .insert(connected_ligth);
}
