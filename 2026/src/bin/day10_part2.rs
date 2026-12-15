use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;
use std::io;
use std::io::BufRead;
// https://adventofcode.com/2026/day/10

#[derive(Eq, PartialEq)]
struct Node {
    value: char,
    coord: Coord,
    target_distance: usize,
    visited: bool,
}

type Matrix = Vec<Vec<Node>>;
type Coord = (usize, usize);
type Shelters = Vec<Coord>;
type Regions = Vec<(Matrix, Shelters)>;

#[derive(Eq, PartialEq)]
struct State<'a> {
    g: usize,
    nodes: Vec<&'a Node>,
}

impl Ord for State<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_f = self.g
            + self.nodes.iter().map(|v| v.target_distance).max().unwrap();

        let other_f = other.g
            + other.nodes.iter().map(|v| v.target_distance).max().unwrap();

        if self_f > other_f {
            return Ordering::Greater;
        }
        Ordering::Less
    }
}

impl PartialOrd for State<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut regions: Regions = vec![(Matrix::new(), Shelters::new())]; //Create regions with first matrix region and empty shelter list

    read_file(&mut regions);

    // print(&regions);

    for region in regions.iter_mut() {
        let (matrix, shelters) = region;

        for &shelter in shelters.iter() {
            define_target_size(matrix, shelter);
        }

        let nodes: Vec<&Node> = shelters
            .iter()
            .map(|&shelter| &matrix[shelter.0][shelter.1])
            .collect();

        find_path(matrix, State { g: 0, nodes });

        // let a : Vec<(
        //     Vec<Vec<(char, usize, usize, usize, bool)>>, Vec<(char, usize, usize, usize, bool)>
        // )>;
    }


    // let mut total = 1usize;
    // println!("Total: {}", total);
}

// A* algorithm
fn find_path(matrix: &Matrix, start_state: State) {
    let mut priority_queue: BinaryHeap<State> = BinaryHeap::new();
    let shortest_path: HashMap<State, usize> = HashMap::new();

    priority_queue.push(start_state);

    // while let Some(node) = priority_queue.pop() {
    //     todo!()
    // }
    println!()
}

// BFS algorithm
fn define_target_size(matrix: &mut Matrix, start_node: Coord) {
    let mut queue: VecDeque<Coord> = VecDeque::new();

    matrix[start_node.0][start_node.1].target_distance = 0;
    matrix[start_node.0][start_node.1].visited = true;
    queue.push_back(start_node);

    while let Some(node) = queue.pop_front() {
        for &side in get_sides(matrix, node.0, node.1).iter().flatten() {
            if matrix[side.0][side.1].visited || matrix[side.0][side.1].value == '#' {
                continue;
            }

            matrix[side.0][side.1].target_distance = matrix[node.0][node.1].target_distance + 1;
            matrix[side.0][side.1].visited = true;

            if matrix[side.0][side.1].value == '@' {
                return;
            }

            queue.push_back(side);
        }
    }
    panic!();
}

fn get_sides(matrix: &Matrix, ri: usize, ci: usize) -> [Option<(usize, usize)>; 4] {
    [
        if ci > 0  { Some((ri, ci - 1)) } else { None },
        if ri > 0  { Some((ri - 1, ci)) } else { None },
        if ci < matrix[0].len() - 1 { Some((ri, ci + 1)) } else { None },
        if ri < matrix.len() - 1  { Some((ri + 1, ci)) } else { None },
    ]
}

fn read_file(regions: &mut Regions) {
    let file = fs::File::open("./2026/input_files/day10_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut ri = 0usize;

    for result_line in reader.lines() {
        let line = result_line.unwrap();

        if line.is_empty() {
            regions.push((Matrix::new(), Shelters::new()));
            ri = 0usize;
            continue
        }

        regions.last_mut().unwrap().0.push(Vec::new()); //Add new empty row to matrix

        for (ci, value) in line.chars().enumerate() {
            let region = regions.last_mut().unwrap();

            region.0.last_mut().unwrap().push(Node {
                value,
                coord: (ri, ci),
                target_distance: 0,
                visited: false
            }); //Add new node to new matrix row

            let node= region.0.last().unwrap().last().unwrap();

            if node.value == 'S' {
                region.1.push((node.coord.0, node.coord.1)); //Add new node to shelter
            }
        }

        ri += 1;
    }
}

fn print(regions: &Regions) {
    for region in regions {
        for row in &region.0 {
            for node in row {
                print!("[{}] ", node.coord.1);
            }
            print!(" END");
            println!();
        }
        println!();
    }
}