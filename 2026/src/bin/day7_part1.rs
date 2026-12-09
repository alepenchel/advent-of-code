use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/7

fn main() {
    const TO_FIND: &str = "SHOVEL";

    let file = fs::File::open("./2026/input_files/day7_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut lines: Vec<String> = Vec::new();
    let mut items_position_map: HashMap<String, (usize, usize)> = HashMap::new();

    for result_line in reader.lines() {
        lines.push(result_line.unwrap());
    }

    while !lines.is_empty() && !items_position_map.contains_key(TO_FIND) {
        lines.retain(|line| {
            !handle_at(line, &mut items_position_map)
                && !handle_from(line, &mut items_position_map)
                && !handle_between(line, &mut items_position_map)
        });
    }

    println!("SHOVEL is at {},{}", items_position_map[TO_FIND].0, items_position_map[TO_FIND].1);
}

fn handle_at(line: &String, items_position_map: &mut HashMap<String, (usize, usize)>) -> bool {
    if line.contains(" is at ") {
        if let Some((item, coordinates)) = line.split_once(" is at ") {
            let mut parts = coordinates
                .split(",")
                .map(|v| v.trim().parse::<usize>().unwrap());

            items_position_map.insert(
                item.to_string(),
                (parts.next().unwrap(), parts.next().unwrap()),
            );

            return true;
        }
        panic!("Problem handling AT");
    }
    false
}

fn handle_from(line: &String, items_position_map: &mut HashMap<String, (usize, usize)>) -> bool {
    if line.contains(" from ") {
        if let Some((item_with_calculation, other_item)) = line.split_once(" from ") {
            if !items_position_map.contains_key(other_item) {
                return false;
            }
            if let Some((item, calculation)) = item_with_calculation.split_once(" is ") {
                if let Some((row_calculation, column_calculation)) = calculation.split_once(",") {
                    let row_value= calculate(row_calculation, items_position_map[other_item].0);
                    let column_value= calculate(column_calculation, items_position_map[other_item].1);
                    items_position_map.insert(item.to_string(), (row_value, column_value));
                    return true;
                }
            }
        }
        panic!("Problem handling FROM");
    }
    false
}

fn calculate(
    calcul: &str,
    item_value: usize,
) -> usize {
    if calcul.chars().next().unwrap() == '+' {
        item_value + calcul[1..].parse::<usize>().unwrap()
    } else {
        item_value - calcul[1..].parse::<usize>().unwrap()
    }
}

fn handle_between(
    line: &String,
    items_position_map: &mut HashMap<String, (usize, usize)>,
) -> bool {
    if line.contains(" is between ") {
        if let Some((item, other_items)) = line.split_once(" is between ") {
            if let Some((other_item_1, other_item_2)) = other_items.split_once(" and ") {
                if !items_position_map.contains_key(other_item_1) || !items_position_map.contains_key(other_item_2) {
                    return false;
                }

                let oi1_row_value = items_position_map[other_item_1].0;
                let oi1_column_value = items_position_map[other_item_1].1;

                let oi2_row_value = items_position_map[other_item_2].0;
                let oi2_column_value = items_position_map[other_item_2].1;

                let row_value = (oi1_row_value + oi2_row_value) / 2;
                let column_value = (oi1_column_value + oi2_column_value) / 2;
                items_position_map.insert(item.to_string(), (row_value, column_value));
                return true;
            }
        }
        panic!("Problem handling BETWEEN");
    }
    false
}
