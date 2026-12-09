use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;
use year_2026::{gauss_jordan_f64, print_matrix_f64};

// https://adventofcode.com/2026/day/7

type Equation = (Option<String>, f64, Option<String>, f64, Option<String>, f64, f64, f64);

fn main() {
    const TO_FIND: &str = "X";

    let file = fs::File::open("./2026/input_files/day7_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut variable_position_map: HashMap<String, usize> = HashMap::new();

    let mut equations : Vec<Equation> = Vec::new();

    for result_line in reader.lines() {
        let line = result_line.unwrap();

        let eq = at_equation(&line)
            .or_else(|_| from_equation(&line))
            .or_else(|_| between_equation(&line))
            .unwrap();

        define_variable_position(&eq.0, &mut variable_position_map);
        define_variable_position(&eq.2, &mut variable_position_map);
        define_variable_position(&eq.4, &mut variable_position_map);

        equations.push(eq);
    }

    let mut equation_matrix: Vec<Vec<f64>> = build_equation_matrix(&equations, &variable_position_map);
    // print_matrix_f64(&equation_matrix); // PRINT FOR TEST
    // println!();
    gauss_jordan_f64(&mut equation_matrix, variable_position_map.len());
    // print_matrix_f64(&equation_matrix); // PRINT FOR TEST

    let var_pos_size = variable_position_map.len() + 2;
    let column_to_find = variable_position_map[TO_FIND];
    for (ri, row) in equation_matrix.iter().enumerate() {
        if equation_matrix[ri][column_to_find] == 1f64 {
            println!("X is at {},{}",
                     equation_matrix[ri][var_pos_size-2],
                     equation_matrix[ri][var_pos_size-1]);
            break;
        }
    }
}

fn build_equation_matrix(equations: &Vec<Equation>, variable_position_map: &HashMap<String, usize>) -> Vec<Vec<f64>> {
    let mut equation_matrix: Vec<Vec<f64>> = Vec::new();

    for eq in equations {
        let eq_row_size = variable_position_map.len() + 2;

        let mut eq_row = vec![0f64; eq_row_size];

        eq_row[variable_position_map[eq.0.as_ref().unwrap()]] = eq.1;
        if let Some(index) = eq.2.as_ref() {
            eq_row[variable_position_map[index]] = eq.3;
        }
        if let Some(index) = eq.4.as_ref() {
            eq_row[variable_position_map[index]] = eq.5;
        }
        eq_row[eq_row_size-2] = eq.6;
        eq_row[eq_row_size-1] = eq.7;

        equation_matrix.push(eq_row);
    }

    equation_matrix
}

fn define_variable_position(variable: &Option<String>, variable_position_map: &mut HashMap<String, usize>) {
    if let Some(variable) = variable {
        let next_position = variable_position_map.len();
        variable_position_map.entry(variable.to_string()).or_insert(next_position);
    }
}

fn at_equation(line: &str) -> Result<Equation, &str> {
    if line.contains(" is at ") {
        if let Some((item, coordinates)) = line.split_once(" is at ") {
            let mut parts = coordinates
                .split(",")
                .map(|v| v.trim().parse::<f64>().unwrap());

            return Ok((
                Some(item.to_string()), 1f64,
                None, 0f64,
                None, 0f64,
                parts.next().unwrap(),
                parts.next().unwrap()
            ));
        }
    }
    Err("Problem in AT equation")
}

fn from_equation(line: &str) -> Result<Equation, &str> {
    if line.contains(" from ") {
        if let Some((item_with_calculation, other_item)) = line.split_once(" from ") {
            if let Some((item, calculation)) = item_with_calculation.split_once(" is ") {
                if let Some((row_calculation, column_calculation)) = calculation.split_once(",") {
                    return Ok((
                        Some(item.to_string()), 1f64,
                        Some(other_item.to_string()), -1f64,
                        None, 0f64,
                        row_calculation.parse::<f64>().unwrap(),
                        column_calculation.parse::<f64>().unwrap()
                    ));
                }
            }
        }
    }
    Err("Problem in FROM equation")
}

fn between_equation(line: &str) -> Result<Equation, &str> {
    if line.contains(" is between ") {
        if let Some((item, other_items)) = line.split_once(" is between ") {
            if let Some((other_item_1, other_item_2)) = other_items.split_once(" and ") {
                return Ok((
                    Some(item.to_string()), 2f64,
                    Some(other_item_1.to_string()), -1f64,
                    Some(other_item_2.to_string()), -1f64,
                    0f64, 0f64
                ));
            }
        }
    }
    Err("Problem in BETWEEN equation")
}