use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/7

fn main() {
    const TO_FIND: &str = "X";


    let file = fs::File::open("./2026/input_files/day7_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut lines: Vec<String> = Vec::new();
    let mut items_position_map: HashMap<String, (usize, usize)> = HashMap::new();

    for result_line in reader.lines() {
        lines.push(result_line.unwrap());
    }

    items_position_map.insert(String::from("H"), (0usize, 0usize));

    while !lines.is_empty() && !items_position_map.contains_key(TO_FIND) {
        println!("MISSING: {}", lines.len());

        let prev_len = lines.len();

        lines.retain(|line| {
            !handle_at(line, &mut items_position_map)
                && !handle_from(line, &mut items_position_map)
                && !handle_between(line, &mut items_position_map)
        });

        if lines.len() == prev_len {
            println!("Stuck with {} unresolved lines", lines.len());
            break;
        }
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
            if let Some((item, calculation)) = item_with_calculation.split_once(" is ") {
                if let Some((row_calculation, column_calculation)) = calculation.split_once(",") {
                    if items_position_map.contains_key(other_item) {
                        let row_value= items_position_map[other_item].0 as i32 + difference(row_calculation);
                        let column_value= items_position_map[other_item].1 as i32 + difference(column_calculation);
                        items_position_map.insert(item.to_string(), (row_value as usize, column_value as usize));
                        return true;
                    } else if items_position_map.contains_key(item) {
                        let row_value= items_position_map[item].0 as i32 - difference(row_calculation);
                        let column_value= items_position_map[item].1 as i32 - difference(column_calculation);
                        items_position_map.insert(other_item.to_string(), (row_value as usize, column_value as usize));
                        return true;
                    }
                    return false;
                }

            }
        }
        panic!("Problem handling FROM");
    }
    false
}

fn difference(
    calcul: &str,
) -> i32 {
    if calcul.chars().next().unwrap() == '+' {
        0 + calcul[1..].parse::<i32>().unwrap()
    } else {
        0 - calcul[1..].parse::<i32>().unwrap()
    }
}

fn handle_between(
    line: &String,
    items_position_map: &mut HashMap<String, (usize, usize)>,
) -> bool {
    if line.contains(" is between ") {
        if let Some((item, other_items)) = line.split_once(" is between ") {
            if let Some((other_item_1, other_item_2)) = other_items.split_once(" and ") {
                if items_position_map.contains_key(other_item_1) && items_position_map.contains_key(other_item_2) {
                    let row_value = (items_position_map[other_item_1].0 + items_position_map[other_item_2].0) / 2;
                    let column_value = (items_position_map[other_item_1].1 + items_position_map[other_item_2].1) / 2;
                    items_position_map.insert(item.to_string(), (row_value, column_value));
                    return true;
                } else if items_position_map.contains_key(other_item_1) && items_position_map.contains_key(item) {
                    let row_value = 2 * items_position_map[item].0 - items_position_map[other_item_1].0;
                    let column_value = 2 * items_position_map[item].1 - items_position_map[other_item_1].1;
                    items_position_map.insert(other_item_2.to_string(), (row_value, column_value));
                    return true;
                } else if items_position_map.contains_key(item) && items_position_map.contains_key(other_item_2) {
                    let row_value = 2 * items_position_map[item].0 - items_position_map[other_item_2].0;
                    let column_value = 2 * items_position_map[item].1 - items_position_map[other_item_2].1;
                    items_position_map.insert(other_item_1.to_string(), (row_value, column_value));
                    return true;
                }
                return false;
            }
        }
        panic!("Problem handling BETWEEN");
    }
    false
}