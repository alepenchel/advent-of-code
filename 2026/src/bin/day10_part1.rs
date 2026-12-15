use std::collections::VecDeque;
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/10

type Node = (char, usize, usize, usize, bool); // value, row_index, column_index, target_distance, visited
type Matrix = Vec<Vec<Node>>;
type Shelters = Vec<Node>;
type Regions = Vec<(Matrix, Shelters)>;

fn main() {
    let mut regions: Regions = vec![(Matrix::new(), Shelters::new())]; //Create regions with first matrix region and empty shelter list

    read_file(&mut regions);

    print(&regions);

    let mut total = 1usize;
    for region in regions {
        let mut matrix = region.0;
        let mut subtotal = 0usize;
        for shelter in region.1 {
            subtotal += find_path(&mut matrix, shelter);
        }
        total *= subtotal;
    }

    println!("Total: {}", total);
}

// BFS algorithm
fn find_path(matrix: &mut Matrix, start_node: Node) -> usize {
    let mut queue: VecDeque<Node> = VecDeque::new();

    matrix[start_node.1][start_node.2].3 = 0;
    matrix[start_node.1][start_node.2].4 = true;
    queue.push_back(start_node);

    while let Some(node) = queue.pop_front() {
        for side in get_sides(matrix, node.1, node.2).iter().flatten() {
            if matrix[side.1][side.2].4 || matrix[side.1][side.2].0 == '#' {
                continue;
            }

            matrix[side.1][side.2].3 = node.3 + 1;
            matrix[side.1][side.2].4 = true;

            if side.0 == '@' {
                return matrix[side.1][side.2].3;
            }

            queue.push_back(matrix[side.1][side.2])
        }
    }
    panic!();
}

fn get_sides(matrix: &Matrix, ri: usize, ci: usize) -> [Option<Node>; 4] {
    [
        if ci > 0  { Some(matrix[ri][ci-1]) } else { None },
        if ri > 0  { Some(matrix[ri-1][ci]) } else { None },
        if ci < matrix[0].len()-1 { Some(matrix[ri][ci+1]) } else { None },
        if ri < matrix.len()-1  { Some(matrix[ri+1][ci]) } else { None },
    ]
}

fn read_file(regions: &mut Regions) {
    let file = fs::File::open("./2026/input_files/day10_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut region_size = regions.len();

    let mut ri = 0usize;

    for result_line in reader.lines() {
        let line = result_line.unwrap();

        if line.is_empty() {
            regions.push((Matrix::new(), Shelters::new()));
            region_size = regions.len();
            ri = 0usize;
            continue
        }

        let row: Vec<Node> = line.chars().enumerate()
            .map(| (ci, v) | (v, ri, ci, 0, false))
            .inspect(|&node| {
                if node.0 == 'S' {
                    regions[region_size-1].1.push(node); //Add shelter
                }
            })
            .collect();

        regions[region_size-1].0.push(row); //Add matrix

        ri += 1;
    }
}

fn print(regions: &Regions) {
    for region in regions {
        for row in &region.0 {
            for column in row {
                print!("[{}] ", column.0);
            }
            print!(" END");
            println!();
        }
        println!();
    }
}