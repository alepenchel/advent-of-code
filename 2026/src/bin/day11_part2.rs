use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/11

type Interval = (i64, i64);
type Intervals = Vec<Interval>;

fn main() {
    let file = fs::File::open("./2026/input_files/day11_real.txt").unwrap();

    let reader = io::BufReader::new(file);
    let lines: Vec<String> = reader.lines().flatten().collect();

    let mut intervals: Intervals = vec![(2026, 2026)];

    for line in lines.iter().rev() {
        let line = &line[6..];

        intervals = if let Some((calcul, cond)) =
            line.split_once(" if acc ")
        {
            intervals.iter()
                .flat_map(|&interval|
                    execute_calculation_with_condition(
                        calcul, cond, interval
                    )
                )
                .collect()
        } else {
            intervals.iter()
                .map(|&interval|
                    execute_calculation(line, interval)
                )
                .collect()
        };

        intervals = merge_intervals(intervals);
    }

    let count: i128 = intervals.iter()
        .map(|&(min, max)| max as i128 - min as i128 + 1)
        .sum();

    println!("Intervals: {:?}", intervals);
    println!("Count: {}", count);
}

fn execute_calculation_with_condition(
    calcul: &str,
    cond: &str,
    interval: Interval,
) -> Intervals {
    let mut parts = cond.split_whitespace();

    let cond_oper = parts.next().unwrap();
    let cond_value = parts.next().unwrap().parse::<i64>().unwrap();

    // EXECUTED
    let executed = execute_calculation(calcul, interval);

    let mut result = filter_interval_by_condition(
        executed, cond_oper, cond_value, true
    );

    // NOT EXECUTED
    result.extend(filter_interval_by_condition(
        interval, cond_oper, cond_value, false
    ));

    result
}

fn filter_interval_by_condition(
    interval: Interval,
    op: &str,
    c: i64,
    executed: bool,
) -> Intervals {
    let (min, max) = interval;

    let candidates = match (op, executed) {
        ("<", true) | (">=", false) => vec![(min, max.min(c - 1))],
        (">", true) | ("<=", false) => vec![(min.max(c + 1), max)],
        ("<=", true) | (">", false) => vec![(min, max.min(c))],
        (">=", true) | ("<", false) => vec![(min.max(c), max)],
        ("=", true) => vec![(min.max(c), max.min(c))],
        ("=", false) => vec![(min, max.min(c - 1)), (min.max(c + 1), max),],
        _ => panic!("unknown condition operator: {op}"),
    };

    candidates.into_iter()
        .filter(|&(min, max)| min <= max)
        .collect()
}

fn execute_calculation(
    calcul: &str,
    interval: Interval,
) -> Interval {
    let (acc_signal, constant) = parse_expr(calcul);

    let a = (interval.0 - constant) * acc_signal;
    let b = (interval.1 - constant) * acc_signal;

    (a.min(b), a.max(b))
}

fn merge_intervals(mut intervals: Intervals) -> Intervals {
    intervals.sort_unstable();

    let mut merged: Intervals = Vec::new();

    for (min, max) in intervals {
        if let Some(last) = merged.last_mut() {
            if min <= last.1.saturating_add(1) {
                last.1 = last.1.max(max);
                continue;
            }
        }

        merged.push((min, max));
    }

    merged
}

fn parse_expr(line: &str) -> (i64, i64) {
    let parts: Vec<&str> = line.split_whitespace().collect();

    match (parts[0], parts[1], parts[2]) {
        ("acc", "+", n) => (1, n.parse::<i64>().unwrap()),
        ("acc", "-", n) => (1, -n.parse::<i64>().unwrap()),
        (n, "+", "acc") => (1, n.parse::<i64>().unwrap()),
        (n, "-", "acc") => (-1, n.parse::<i64>().unwrap()),
        _ => panic!("unexpected expression: {line}"),
    }
}