use std::fs;
use std::io;
use std::io::{BufRead, Write};
use year_2026::print_matrix;

// https://adventofcode.com/2026/day/9

type Matrix = Vec<Vec<char>>;

fn main() {
    let file = fs::File::open("./2026/input_files/day9_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut matrix: Matrix = Vec::new();

    for result_line in reader.lines() {
        matrix.push(result_line.unwrap().chars().collect());
    }

    // print_matrix(&matrix);

    loop {
        if !draw_based_in_blocked_path(&mut matrix) && !draw_based_in_existing_path(&mut matrix) {
            break;
        }
    }

    // print_matrix(&matrix);

    let content: String = matrix
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");

    let _ = fs::write("./2026/input_files/day9_real_2.txt", content);

    println!("Total time: {}", calculate(&matrix));
}

fn calculate(matrix: &Matrix) -> usize {
    let rows = matrix.len();
    let cols = matrix[0].len();

    let mut total_time = 0usize;

    for ri in 0..rows {
        for ci in 0..cols {
            let value = matrix[ri][ci];
            let base_print_time = get_base_print_time(value);
            let factor = (ci * 1000) + (ri * 1) + 1;
            if base_print_time == 0 {
                continue;
            } else if factor == 0 {
                total_time += base_print_time
            } else {
                total_time += base_print_time * factor;
            }
        }
    }

    total_time
}

fn get_base_print_time(value: char) -> usize {
    match value {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0
    }
}

fn draw_based_in_existing_path(matrix: &mut Matrix) -> bool{
    let mut changed = false;

    let rows = matrix.len();
    let cols = matrix[0].len();

    for ri in 0..rows {
        for ci in 0..cols {
            let side_values = get_sides(&matrix, ri, ci);

            let value = matrix[ri][ci];

            if value != '.' {
                continue;
            }

            let left = side_values.0;
            let up = side_values.1;
            let right = side_values.2;
            let down = side_values.3;

            if must_go_left(left) {
                if must_go_up(up) {
                    matrix[ri][ci] = 'J';
                    changed = true;
                } else if must_go_right(right) {
                    matrix[ri][ci] = '-';
                    changed = true;
                } else if must_go_down(down) {
                    matrix[ri][ci] = '7';
                    changed = true;
                }
            } else if must_go_up(up) {
                if must_go_down(down) {
                    matrix[ri][ci] = '|';
                    changed = true;
                } else if must_go_right(right) {
                    matrix[ri][ci] = 'L';
                    changed = true;
                }
            } else if must_go_right(right) && must_go_down(down) {
                matrix[ri][ci] = 'F';
                changed = true;
            }
        }
    }

    changed
}

fn draw_based_in_blocked_path(matrix: &mut Matrix) -> bool {
    let mut changed = false;

    let rows = matrix.len();
    let cols = matrix[0].len();

    for ri in 0..rows {
        for ci in 0..cols {
            let side_values = get_sides(&matrix, ri, ci);

            if matrix[ri][ci] != '.' {
                continue;
            }

            let left = side_values.0;
            let up = side_values.1;
            let right = side_values.2;
            let down = side_values.3;

            if is_left_blocked(left) {
                if is_up_blocked(up) {
                    matrix[ri][ci] = 'F';
                    changed = true;
                } else if is_right_blocked(right) {
                    matrix[ri][ci] = '|';
                    changed = true;
                } else if is_down_blocked(down) {
                    matrix[ri][ci] = 'L';
                    changed = true;
                }
            }  else if is_up_blocked(up) {
                if is_right_blocked(right) {
                    matrix[ri][ci] = '7';
                    changed = true;
                } else if is_down_blocked(down) {
                    matrix[ri][ci] = '-';
                    changed = true;
                }
            } else if is_right_blocked(right) && is_down_blocked(down) {
                matrix[ri][ci] = 'J';
                changed = true;
            }
        }
    }

    changed
}

fn must_go_left(value: char) -> bool {
    value == 'F' || value == 'L' || value == '-'
}

fn must_go_up(value: char) -> bool {
    value == 'F' || value == '7' || value == '|'
}

fn must_go_right(value: char) -> bool {
    value == '7' || value == 'J' || value == '-'
}

fn must_go_down(value: char) -> bool {
    value == 'L' || value == 'J' || value == '|'
}

fn is_left_blocked(value: char) -> bool {
    value == '#' || value == '7' || value == 'J' || value == '|'
}

fn is_up_blocked(value: char) -> bool {
    value == '#' || value == 'J' || value == 'L' || value == '-'
}

fn is_right_blocked(value: char) -> bool {
    value == '#' || value == 'L' || value == 'F' || value == '|'
}

fn is_down_blocked(value: char) -> bool {
    value == '#' || value == 'F' || value == '7' || value == '-'
}

fn get_sides(matrix: &Matrix, ri: usize, ci: usize) -> (char, char, char, char) {
    (
        if ci > 0  { matrix[ri][ci-1] } else { '#' },
        if ri > 0  { matrix[ri-1][ci] } else { '#' },
        if ci < matrix[0].len()-1 { matrix[ri][ci+1] } else { '#' },
        if ri < matrix.len()-1  { matrix[ri+1][ci] } else { '#' },
    )
}