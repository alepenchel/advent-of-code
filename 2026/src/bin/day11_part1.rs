use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/11

fn main() {
    let file = fs::File::open("./2026/input_files/day11_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut acc = 2026i64;

    for result_line in reader.lines() {
        let line = result_line.unwrap()[6..].to_string();

        if let Some((calcul, cond))= line.split_once(" if acc ") {
            let cond_oper = cond.chars().nth(0).unwrap();
            let cond_value = cond[2..].parse::<i64>().unwrap();
            if check_condition(cond_oper, acc, cond_value) {
                acc = execute_calculation(calcul, acc);
            }
            continue
        }
        acc = execute_calculation(&line, acc);
    }

    println!("Total: {}", acc);
}

fn check_condition(op: char, a: i64, b: i64) -> bool {
    match op {
        '<' => a < b,
        '>' => a > b,
        '=' => a == b,
        _ => panic!("unknown condition operator: {op}"),
    }
}

fn execute_calculation(calcul: &str, acc: i64) -> i64 {
    let (acc_signal, constant) = parse_expr(calcul);

    // Multiply acc for signal to invert it if necessary.
    // This way calculation can be done always with + operator.
    // Constant was inverted in parse_expr function when necessary.
    acc * acc_signal + constant
}

fn parse_expr(line: &str) -> (i64, i64) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    // parts is [left, op, right]
    match (parts[0], parts[1], parts[2]) {
        ("acc", "+", n) => (1, n.parse::<i64>().unwrap()),
        ("acc", "-", n) => (1, -n.parse::<i64>().unwrap()), // if acc on left side, invert signal from constant
        (n, "+", "acc") => (1, n.parse::<i64>().unwrap()),
        (n, "-", "acc") => (-1, n.parse::<i64>().unwrap()), // if acc on right side, set acc_signal as -1 to invert it on calculation.
        _ => panic!("unexpected expression: {line}"),
    }
}