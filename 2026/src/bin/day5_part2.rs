use std::collections::HashSet;
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/5

fn main() {
    let file = fs::File::open("./2026/input_files/day5_real.txt").unwrap();
    let mut reader = io::BufReader::new(file);

    let mut obtained_numbers : HashSet<u32> = HashSet::new();

    let mut line = String::new();
    let _ = reader.read_line(&mut line);

    let (first_buttons, buttons) = map_operations(&line);

    for first_button in &first_buttons {
        let new_value = calculate(0, first_button);
        obtained_numbers.insert(new_value);
        loop_rec(new_value, &buttons, &mut obtained_numbers);
    }

    let total: u32 = obtained_numbers.iter().sum();
    println!("Total: {}", total);
}

fn loop_rec(actual_value: u32, buttons: &Vec<(char, u32, u32)>, obtained_numbers: &mut HashSet<u32> ) {
    for button in buttons {
        let new_value = calculate(actual_value, button);
        if new_value > 9999 { continue }
        if obtained_numbers.insert(new_value) {
            loop_rec(new_value, buttons, obtained_numbers);
        }
    }
}

fn calculate(actual_value: u32, button_pressed: & (char, u32, u32)) -> u32 {
    return match button_pressed.0 {
        '*' => actual_value * button_pressed.1,
        '/' => actual_value / button_pressed.1,
        'o' => format!("{:o}", actual_value).parse::<u32>().unwrap(),
        'b' => actual_value / 10,
        '-' => { actual_value
            .to_string()
            .replace(&button_pressed.1.to_string(), &button_pressed.2.to_string())
            .parse()
            .unwrap()
        },
        _   => actual_value * 10 + button_pressed.1,
    }
}

fn map_operations(line: &str) -> (Vec<(char, u32, u32)>, Vec<(char, u32, u32)>) {
    let mut first_buttons : Vec<(char, u32, u32)> = Vec::new();
    let mut buttons : Vec<(char, u32, u32)> = Vec::new();

    line.split(" ").for_each(|button| {
        let mut button_chars = button.chars();

        let char_at_index_1 = button_chars.nth(1).unwrap();
        let char_at_index_2 = button_chars.nth(0).unwrap();

        if char_at_index_1 == '*' || char_at_index_1 == '/' {
            buttons.push((char_at_index_1, char_at_index_2.to_digit(10).unwrap(), 0u32));
        } else if char_at_index_1 == 'o' || char_at_index_1 == 'b' {
            buttons.push((char_at_index_1, 0u32, 0u32));
        } else if char_at_index_2 == '-' {
            let char_at_index_4 = button_chars.nth(1).unwrap();
            if char_at_index_1 == '0' {
                let b = (char_at_index_2, char_at_index_1.to_digit(10).unwrap(), char_at_index_4.to_digit(10).unwrap());
                first_buttons.push(b);
                buttons.push(b);
            } else {
                buttons.push((char_at_index_2, char_at_index_1.to_digit(10).unwrap(), char_at_index_4.to_digit(10).unwrap()));
            }
        } else {
            let b = ('d', char_at_index_1.to_digit(10).unwrap(), 0u32);
            first_buttons.push(b);
            buttons.push(b);
        }
    });

    (first_buttons, buttons)
}