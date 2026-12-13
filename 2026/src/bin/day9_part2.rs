use std::fs;
use std::io;
use std::io::BufRead;
use std::time::Instant;
// https://adventofcode.com/2026/day/8

type Matrix = Vec<Vec<char>>;
type Node = (usize, usize, char, char, bool); // Y, X, VALUE, PREVIOUS_DIRECTION, PRE_DETERMINED_VALUE
type MatrixVisited = Vec<Vec<bool>>;


fn main() {
    let start = Instant::now();

    let file = fs::File::open("./2026/input_files/day9_real_2.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut matrix: Matrix = Vec::new();

    let mut obstructions_amount = 0;
    let mut dot_amount = 0;

    for result_line in reader.lines() {
        let line = result_line.unwrap()
            .chars()
            .inspect(|&v|{
                if v == '#' {
                    obstructions_amount += 1;
                }
                if v == '.' {
                    dot_amount += 1;
                }
            })
            .collect();

        matrix.push(line);
    }

    let first_node: Node = find_first_node(&matrix).unwrap();

    let mut stack: Vec<Node> = vec![first_node];
    let mut visited: MatrixVisited = vec![vec![false; matrix[0].len()]; matrix.len()];
    let mut count_visited = 0usize;
    let max_visit = matrix.len() * matrix[0].len() - obstructions_amount;

    while let Some(node) = stack.pop() {
        if visited[node.0][node.1] {
            if !node.4 {
                matrix[node.0][node.1] = '.';
            }

            if node.0 == first_node.0 && node.1 == first_node.1 {
                if count_visited == max_visit {
                    // print_matrix(&matrix);
                    // println!("VISITED: {}", count_visited);
                    // print_matrix(&visited);
                    // println!();

                    break;
                }
                continue;
            }

            visited[node.0][node.1] = false;
            count_visited -= 1;
        } else {
            matrix[node.0][node.1] = node.2;

            stack.push(node);
            visited[node.0][node.1] = true;
            count_visited += 1;

            // print_matrix(&matrix);
            // println!("VISITED: {}", count_visited);
            // print_matrix(&visited);
            // println!();

            let (left, up, right, down) = get_sides(&matrix, node.0, node.1);

            if make_side_invalid(&matrix, (node.0, node.1, node.2))
                || (right != '#' && make_side_invalid(&matrix, (node.0, node.1+1, right)))
                || (down != '#' && make_side_invalid(&matrix, (node.0+1, node.1, down)))
                || (left != '#' && make_side_invalid(&matrix, (node.0, node.1-1, left)))
                || (up != '#' && make_side_invalid(&matrix, (node.0-1, node.1, up))) {
                continue;
            }

            if !node.4 && has_isolated_region(&matrix, &visited, node, max_visit - count_visited,
            ) {
                continue;
            }

            if !is_up_blocked(matrix[node.0][node.1], up) && node.3 != 'v' {
                if up != '.' {
                    stack.push((node.0-1, node.1, up, '^', true));
                } else {
                    stack.push((node.0-1, node.1, 'F', '^', false));
                    stack.push((node.0-1, node.1, '7', '^', false));
                    stack.push((node.0-1, node.1, '|', '^', false));
                }
            }
            if !is_left_blocked(matrix[node.0][node.1], left) && node.3 != '>' {
                if left != '.' {
                    stack.push((node.0, node.1-1, left, '<', true));
                } else {
                    stack.push((node.0, node.1-1, 'F', '<', false));
                    stack.push((node.0, node.1-1, 'L', '<', false));
                    stack.push((node.0, node.1-1, '-', '<', false));
                }
            }
            if !is_down_blocked(matrix[node.0][node.1], down) && node.3 != '^' {
                if down != '.' {
                    stack.push((node.0+1, node.1, down, 'v', true));
                } else {
                    stack.push((node.0+1, node.1, 'J', 'v', false));
                    stack.push((node.0+1, node.1, 'L', 'v', false));
                    stack.push((node.0+1, node.1, '|', 'v', false));
                }
            }
            if !is_right_blocked(matrix[node.0][node.1], right) && node.3 != '<'  {
                if right != '.' {
                    stack.push((node.0, node.1+1, right, '>', true));
                } else {
                    stack.push((node.0, node.1+1, 'J', '>', false));
                    stack.push((node.0, node.1+1, '7', '>', false));
                    stack.push((node.0, node.1+1, '-', '>', false));
                }
            }
        }
    }

    println!("Total time: {}", calculate(&matrix));

    let elapsed = start.elapsed();
    println!("Execution time: {:?}", elapsed);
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

fn find_first_node(matrix: &Matrix) -> Option<Node> {
    for (ri, &value) in matrix[0].iter().enumerate() {
        if value == '#' {
            continue;
        } else if value == '.' {
            return Some((0, ri, 'F', '^', true));
        } else {
            return Some((0, ri, value, '^', true));
        }
    }
    None
}

fn make_side_invalid(
    matrix: &Matrix,
    node: (usize, usize, char),
) -> bool {
    let (left, up, right, down) =
        get_sides(matrix, node.0, node.1);

    let sides = [
        (left, is_left_blocked(node.2, left)),
        (up, is_up_blocked(node.2, up)),
        (right, is_right_blocked(node.2, right)),
        (down, is_down_blocked(node.2, down)),
    ];

    let mut possible = 0;
    let mut required = 0;

    for (value, blocked) in sides {
        if !blocked {
            possible += 1;

            if value != '.' {
                required += 1;
            }
        }
    }

    possible < 2 || required > 2
}

fn is_left_blocked(current: char, left: char) -> bool {
    left == '#' || left == '7' || left == 'J' || left == '|' || current == 'F' || current == 'L' || current == '|'
}

fn is_up_blocked(current: char, up: char) -> bool {
    up == '#' || up == 'J' || up == 'L' || up == '-' || current == 'F' || current == '7' || current == '-'
}

fn is_right_blocked(current: char, right: char) -> bool {
    right == '#' || right == 'L' || right == 'F' || right == '|' || current == '7' || current == 'J' || current == '|'
}

fn is_down_blocked(current: char, down: char) -> bool {
    down == '#' || down == 'F' || down == '7' || down == '-' || current == 'L' || current == 'J' || current == '-'
}

fn get_sides(matrix: &Matrix, ri: usize, ci: usize) -> (char, char, char, char) {
    (
        if ci > 0  { matrix[ri][ci-1] } else { '#' },
        if ri > 0  { matrix[ri-1][ci] } else { '#' },
        if ci < matrix[0].len()-1 { matrix[ri][ci+1] } else { '#' },
        if ri < matrix.len()-1  { matrix[ri+1][ci] } else { '#' },
    )
}

fn has_isolated_region(
    matrix: &Matrix,
    visited: &MatrixVisited,
    node: Node,
    remaining: usize,
) -> bool {
    if remaining == 0 {
        return false;
    }

    let mut seen = vec![
        vec![false; matrix[0].len()];
        matrix.len()
    ];

    let mut stack = vec![(node.0, node.1)];
    let mut reachable = 0;

    while let Some((y, x)) = stack.pop() {
        let current = matrix[y][x];

        let (left, up, right, down) =
            get_sides(matrix, y, x);

        let directions = [
            (0isize, -1isize, is_left_blocked(current, left)),
            (-1, 0, is_up_blocked(current, up)),
            (0, 1, is_right_blocked(current, right)),
            (1, 0, is_down_blocked(current, down)),
        ];

        for (dy, dx, blocked) in directions {
            if blocked {
                continue;
            }

            let ny = (y as isize + dy) as usize;
            let nx = (x as isize + dx) as usize;

            if visited[ny][nx] || seen[ny][nx] {
                continue;
            }

            seen[ny][nx] = true;
            reachable += 1;

            if reachable == remaining {
                return false;
            }

            stack.push((ny, nx));
        }
    }

    reachable != remaining
}