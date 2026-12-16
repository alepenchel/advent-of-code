use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::fs;
use std::io;
use std::io::BufRead;

// https://adventofcode.com/2026/day/10

#[derive(Eq, PartialEq, Hash)]
struct Node {
    value: char,
    coord: Coord,
    target_distance: usize,
    visited: bool,
}

impl Node {
    fn get_coord(&self) -> Coord {
        self.coord
    }
}

type Matrix = Vec<Vec<Node>>;
type Coord = (usize, usize);
type Shelters = Vec<Coord>;
type Robots = Vec<Coord>;
type Regions = Vec<(Matrix, Shelters, Robots)>;

#[derive(Eq, PartialEq, Hash)]
struct State<'a> {
    g: usize,
    nodes: Vec<&'a Node>,
}

impl<'a> State<'a> {
    fn get_coord(&self) -> Vec<Coord> {
        self.nodes.iter().copied().map(Node::get_coord).collect()
    }
}

impl Ord for State<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_f = self.g
            + self.nodes.iter().map(|v| v.target_distance).max().unwrap();

        let other_f = other.g
            + other.nodes.iter().map(|v| v.target_distance).max().unwrap();

        // BinaryHeap in Rust is max-heap.
        // So, calling .pop() or .peek() always returns the largest item based on the type's Ord implementation.
        // Because that, use invert logic here to remove the one with the lowest cost in the path.
        if self_f > other_f {
            return Ordering::Less;
        }
        Ordering::Greater
    }
}

impl PartialOrd for State<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut regions = read_file();

    // print(&regions);

    let mut total = 1usize;

    for region in regions.iter_mut() {
        let (matrix, shelters, robots) = region;

        for &shelter in shelters.iter() {
            define_target_size(matrix, shelter);
        }

        let nodes: Vec<&Node> = robots
            .iter()
            .map(|&robot| &matrix[robot.0][robot.1])
            .collect();

        let subtotal = find_path(matrix, State { g: 0, nodes });

        println!("Subtotal: {}", subtotal);
        total *= subtotal;
    }

    println!("Total: {}", total);
}

fn are_all_robots_in_shelter(nodes: &Vec<&Node>) -> bool {
    nodes.iter().copied().all(|node| node.value == 'S')
}

// Use A* algorithm to find shortest way to move all robots together to their shelters
// Each group movement is a new state. Each state has all individual robot position.
// Use BinaryHeap (PriorityQueue) to loop getting always the lowest cost along the way.
fn find_path(matrix: &Matrix, start_state: State) -> usize {
    let mut priority_queue: BinaryHeap<State> = BinaryHeap::new();
    let mut state_visited: HashSet<Vec<Coord>> = HashSet::new();

    priority_queue.push(start_state);

    while let Some(current_state) = priority_queue.pop() {
        let g = current_state.g + 1;

        let curret_state_coord = current_state.get_coord();

        if are_all_robots_in_shelter(&current_state.nodes) {
            return current_state.g;
        } else if let Some(_) = state_visited.get(&curret_state_coord) {
            continue;
        } else {
            state_visited.insert(curret_state_coord);
        }

        let mut left_nodes: Vec<&Node> = Vec::new();
        let mut up_nodes: Vec<&Node> = Vec::new();
        let mut right_nodes: Vec<&Node> = Vec::new();
        let mut down_nodes: Vec<&Node> = Vec::new();

        for node in current_state.nodes {
            let (left, up, right, down) = get_sides(matrix, node.coord.0, node.coord.1);

            if let Some(coord) = left {
                let left_node = &matrix[coord.0][coord.1];
                if left_node.value != '#' {
                    left_nodes.push(left_node)
                } else {
                    left_nodes.push(&matrix[node.coord.0][node.coord.1])
                }
            }

            if let Some(coord) = up {
                let up_node = &matrix[coord.0][coord.1];
                if up_node.value != '#' {
                    up_nodes.push(&matrix[coord.0][coord.1])
                } else {
                    up_nodes.push(&matrix[node.coord.0][node.coord.1])
                }
            }

            if let Some(coord) = right {
                let right_node = &matrix[coord.0][coord.1];
                if right_node.value != '#' {
                    right_nodes.push(&matrix[coord.0][coord.1])
                } else {
                    right_nodes.push(&matrix[node.coord.0][node.coord.1])
                }
            }

            if let Some(coord) = down {
                let down_node = &matrix[coord.0][coord.1];
                if down_node.value != '#' {
                    down_nodes.push(&matrix[coord.0][coord.1])
                } else {
                    down_nodes.push(&matrix[node.coord.0][node.coord.1])
                }
            }
        }

        priority_queue.push(State { g, nodes: left_nodes });
        priority_queue.push(State { g, nodes: up_nodes });
        priority_queue.push(State { g, nodes: right_nodes });
        priority_queue.push(State { g, nodes: down_nodes });
    }
    panic!();
}

// Use BFS algorithm to find robot individual best path.
// Save H (distance of target/shelter) for each node when searching.
fn define_target_size(matrix: &mut Matrix, start_node: Coord) {
    let mut queue: VecDeque<Coord> = VecDeque::new();

    matrix[start_node.0][start_node.1].target_distance = 0;
    matrix[start_node.0][start_node.1].visited = true;
    queue.push_back(start_node);

    while let Some(node) = queue.pop_front() {
        for &side in get_sides_as_array(matrix, node.0, node.1).iter().flatten() {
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

fn get_sides_as_array(matrix: &Matrix, ri: usize, ci: usize) -> [Option<(usize, usize)>; 4] {
    let (left, up, right, down) = get_sides(matrix, ri, ci);
    [left, up, right, down]
}

fn get_sides(matrix: &Matrix, ri: usize, ci: usize)
    -> (Option<(usize, usize)>, Option<(usize, usize)>, Option<(usize, usize)>, Option<(usize, usize)>)
{
    (
        if ci > 0  { Some((ri, ci - 1)) } else { None },                        //LEFT
        if ri > 0  { Some((ri - 1, ci)) } else { None },                        //UP
        if ci < matrix[0].len() - 1 { Some((ri, ci + 1)) } else { None },       //RIGHT
        if ri < matrix.len() - 1  { Some((ri + 1, ci)) } else { None },    //DOWN
    )
}

fn read_file() -> Regions {
    let file = fs::File::open("./2026/input_files/day10_real.txt").unwrap();
    let reader = io::BufReader::new(file);

    //Create regions with first matrix region with shelter and robot empty lists
    let mut regions: Regions = vec![(Matrix::new(), Shelters::new(), Robots::new())];

    let mut region_line_index = 0usize;

    for result_line in reader.lines() {
        let line = result_line.unwrap();

        if line.is_empty() {
            regions.push((Matrix::new(), Shelters::new(), Robots::new()));
            region_line_index = 0usize;
            continue
        }

        regions.last_mut().unwrap().0.push(Vec::new()); //Add new empty row to matrix

        for (ci, value) in line.chars().enumerate() {
            let region = regions.last_mut().unwrap();

            region.0.last_mut().unwrap().push(Node {
                value,
                coord: (region_line_index, ci),
                target_distance: 0,
                visited: false
            }); //Add new node to new matrix row

            let node= region.0.last().unwrap().last().unwrap();

            if node.value == 'S' {
                region.1.push((node.coord.0, node.coord.1)); //Add new node to shelters
            } else if node.value == '@' {
                region.2.push((node.coord.0, node.coord.1)); //Add new node to robots
            }
        }

        region_line_index += 1;
    }

    regions
}

#[allow(dead_code)]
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