use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

// https://adventofcode.com/2026/day/12

type Node = (char, usize, usize); // (VALUE, ROW, COLUMN)
type NodeBFS = (Node, usize); // (NODE, SIZE_PATH)
type GraphKey = (Vec<(usize, usize)>, char); // ([(ROW, COLUMN)], DIRECTION) List of coordination to avoid conflict of nodes in graph when working recursively
type GraphConnection = (Vec<(usize, usize)>, char, usize); // ([(ROW, COLUMN)], DIRECTION, COST)
type Graph = HashMap<GraphKey, Vec<GraphConnection>>;
type Matrix = Vec<Vec<char>>;
type Room = (char, Matrix, Matrix);
type Rooms = HashMap<char, Room>;

#[derive(Debug, PartialEq, Eq)]
struct State {
    key: GraphKey,
    cost: usize
}

impl Ord for State {
    /// Gives lower costs higher priority in the heap and breaks ties by graph key.
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
            .then_with(|| self.key.cmp(&other.key))
    }
}

impl PartialOrd for State {
    /// Returns the same ordering as `Ord::cmp`.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Prints the minimum steps from left to right through room `T` at depth 9 and the elapsed time.
fn main() {
    let start = Instant::now();

    let file = File::open("./2026/input_files/day12_real.txt").unwrap();

    let rooms = read_lines(file);

    let mut depth_room_map: HashMap<String, Graph> = HashMap::new();

    for room in &rooms {
        let level_zero_key = format!("{}@0", room.0);

        let deployed_graph = find_path(&room.1.2);
        depth_room_map.insert(level_zero_key.clone(), deployed_graph);

        // println!("ROOM: {}", level_zero_key);
        // println!("{:?}", &depth_room_map[&level_zero_key])
    }

    for level in 0..9usize {
        find_next_level(&rooms, &mut depth_room_map, level);
    }

    let fewest_step = depth_room_map["T@9"].iter().filter(|(key, _)| key.1 == 'L')
        .flat_map(|(_, connections)| connections)
        .filter(|conn| conn.1 == 'R')
        .map(|conn| conn.2)
        .min();

    println!("Total: {}", fewest_step.unwrap());
    println!("Execution time: {:?}", start.elapsed());
}

/// Combines subroom graphs at `level` and stores minimum doorway-to-doorway costs at `level + 1`.
fn find_next_level(rooms: &Rooms, depth_room_map: &mut HashMap<String, Graph>, level: usize) {
    for room in rooms {
        let mut graph: Graph = Graph::new();

        for (ri, row) in room.1.1.iter().enumerate() {
            for (ci, item) in row.iter().enumerate() {
                let item_level_key = format!("{item}@{level}");
                let current_graph = depth_room_map.get(&item_level_key).unwrap();

                for (graph_key, graph_conn) in mount_external_graph_node(current_graph, &room.1.1, ri, ci, level, &depth_room_map) {
                    add_to_graph(&mut graph, graph_key, graph_conn);
                }

                for (graph_key, graph_conn_list) in mount_internal_graph_node(current_graph, ri, ci) {
                    for graph_conn in graph_conn_list {
                        add_to_graph(&mut graph, graph_key.clone(), graph_conn);
                    }
                }
            }
        }

        // validate(&room.1.1, &graph);

        let room_level_key = format!("{}@{}", room.0, level+1);
        // println!("ROOM: {}", room_level_key);
        depth_room_map.insert(room_level_key, dijkstra(&graph, room.1.1.len(), room.1.1[0].len()));
        // println!("{:?}", &depth_room_map[&format!("{}@{}", room.0, level+1)])
    }
}

/// Builds a graph of minimum costs between distinct, reachable exterior doorways.
fn dijkstra(graph: &Graph, row_size: usize, column_size: usize) -> Graph {
    let mut new_graph = Graph::new();

    for start_key in graph.keys().filter(|k| is_external_door(k, row_size, column_size))
    {
        let mut priority_queue: BinaryHeap<State> = BinaryHeap::new();
        let mut state_visited: HashSet<GraphKey> = HashSet::new();

        priority_queue.push(State {
            key: (start_key.clone()),
            cost: 0usize
        });

        while let Some(state) = priority_queue.pop() {
            if !state_visited.insert(state.key.clone()) {
                continue;
            }

            if  *start_key != state.key && is_external_door(&state.key, row_size, column_size) {
                let new_connection = (state.key.0.clone(), state.key.1, state.cost);
                add_to_graph(&mut new_graph, start_key.clone(), new_connection);
            }

            for graph_connections in &graph[&state.key] {
                let conn_key = (graph_connections.0.clone(), graph_connections.1);
                if !state_visited.contains(&conn_key) {
                    priority_queue.push( State {
                        key: conn_key,
                        cost: state.cost + graph_connections.2
                    });
                }
            }
        }
    }

    new_graph
}

/// Checks whether the door's outermost coordinates lie on the edge it faces.
fn is_external_door(
    key: &GraphKey,
    row_size: usize,
    column_size: usize,
) -> bool {
    let (row, column) = key.0[0];

    match key.1 {
        'L' => column == 0,
        'R' => column == column_size - 1,
        'U' => row == 0,
        'D' => row == row_size - 1,
        _ => false,
    }
}

/// Copies a subroom's graph and prefixes every doorway's coordinates with the subroom's position.
fn mount_internal_graph_node(
    current_graph: &Graph,
    ri: usize, ci: usize,
) -> Graph {
    let mut graph: Graph = Graph::new();
    for (key, conn) in current_graph {
        let mut new_key = key.clone();
        new_key.0.insert(0, (ri, ci));

        let mut new_conn = conn.clone();
        new_conn.iter_mut()
            .for_each(|v| v.0.insert(0, (ri, ci)));

        graph.insert(new_key, new_conn);
    }
    graph
}

/// Links aligned doorways to the right and lower neighbors with one-step edges in both directions.
fn mount_external_graph_node(
    current_graph: &Graph,
    matrix: &Matrix,
    ri: usize, ci: usize,
    level: usize,
    depth_room_map: &HashMap<String, Graph>
) -> Vec<(GraphKey, GraphConnection)> {
    let mut graph_nodes: Vec<(GraphKey, GraphConnection)> = Vec::new();

    // println!("Room: {}", item_level_key);
    // println!("Path: {:?}", current_graph);

    let (_, _, right_graph, down_graph) = get_level_sides(matrix, ri, ci, level, &depth_room_map);

    if let Some(graph) = right_graph && !graph.is_empty() {                                    // There is RIGHT room ?
        for c_graph in current_graph.keys().filter(|k| k.1 == 'R') {            // Get all RIGHT door from CURRENT room.
            for r_graph in graph.keys().filter(|k| k.1 == 'L') {                // Get all LEFT door from RIGHT room.

                let aligned = r_graph.0.iter().map(|(r, _)| r)    // Compare every RIGHT door with LEFT door.
                    .eq(c_graph.0.iter().map(|(r, _)| r));

                if aligned {                                                                                // Connect them if aligned.
                    // println!("Right Path: {:?}", right_graph);
                    for (graph_key, graph_conn) in mount_node(&c_graph, ri, ci, 'R', &r_graph, ri, ci+1, 'L') {
                        graph_nodes.push((graph_key, graph_conn));
                    }
                }
            }
        }
    }
    if let Some(graph) = down_graph && !graph.is_empty() {                                     // There is DOWN room ?
        for c_graph in current_graph.keys().filter(|k| k.1 == 'D') {            // Get all DOWN door from CURRENT room.
            for d_graph in graph.keys().filter(|k| k.1 == 'U') {                // Get all UP door from DOWN room.

                let aligned = d_graph.0.iter().map(|(_, c)| c)
                    .eq(c_graph.0.iter().map(|(_, c)| c));

                if aligned {                                                                                // Connect them if aligned.
                    // println!("Down Path: {:?}", down_graph);
                    for (graph_key, graph_conn) in mount_node(&c_graph, ri, ci, 'D', &d_graph, ri+1, ci, 'U') {
                        graph_nodes.push((graph_key, graph_conn));
                    }
                }
            }
        }
    }

    graph_nodes
}

/// Prefixes two doorways with their subroom coordinates and returns a one-step edge in each direction.
fn mount_node(
    current_graph: &GraphKey, cri: usize, cci: usize, c_direction: char,
    side_graph: &GraphKey, sri: usize, sci: usize, s_direction: char,
) -> [(GraphKey, GraphConnection); 2] {
    let mut c_coords = current_graph.0.clone();
    c_coords.insert(0, (cri, cci));

    let mut r_coords = side_graph.0.clone();
    r_coords.insert(0, (sri, sci));

    let graph_key = (c_coords.clone(), c_direction);
    let graph_conn = (r_coords.clone(), s_direction, 1usize);
    let new_curr_graph = (graph_key, graph_conn);

    let graph_key = (r_coords, s_direction);
    let graph_conn = (c_coords, c_direction, 1usize);
    let new_side_graph = (graph_key, graph_conn);

    [new_curr_graph, new_side_graph]
}

/// Looks up neighboring room graphs at `level` in left, up, right, and down order.
/// A position outside the matrix yields `None`.
fn get_level_sides<'a>(
    matrix: &Matrix,
    ri: usize, ci: usize,
    level: usize,
    depth_room_map: &'a HashMap<String, Graph>) -> (Option<&'a Graph>, Option<&'a Graph>, Option<&'a Graph>, Option<&'a Graph>)
{
    (
        if ci > 0  {
            let depth_key = format!("{}@{}", matrix[ri][ci-1].to_string(), level);
            Some(&depth_room_map[&depth_key])
        } else { None },
        if ri > 0  {
            let depth_key = format!("{}@{}", matrix[ri-1][ci].to_string(), level);
            Some(&depth_room_map[&depth_key])
        } else { None },
        if ci < matrix[0].len()-1 {
            let depth_key = format!("{}@{}", matrix[ri][ci+1].to_string(), level);
            Some(&depth_room_map[&depth_key])
        } else { None },
        if ri < matrix.len()-1  {
            let depth_key = format!("{}@{}", matrix[ri+1][ci].to_string(), level);
            Some(&depth_room_map[&depth_key])
        } else { None },
    )
}

/// Uses breadth-first search to build a graph of shortest distances from each open
/// doorway to the other reachable boundary cells.
fn find_path(matrix: &Matrix) -> Graph {
    let mut graph = Graph::new();

    let last_row = matrix.len() - 1;
    let last_column = matrix[0].len() -1;
    let start_node_list = find_all_start_node(matrix);

    for start_node_bfs in start_node_list {
        let mut visited: HashSet<Node> = HashSet::new();
        let mut queue: VecDeque<NodeBFS> = VecDeque::new();

        visited.insert(start_node_bfs.0);
        queue.push_back((start_node_bfs.0, 0));

        while let Some(node_bfs) = queue.pop_front() {
            let sides = get_sides(matrix, node_bfs.0);

            if node_bfs.0 != start_node_bfs.0 && sides.iter().flatten().count() < 4 {
                let start_node_door = define_door_side(start_node_bfs.0, last_row, last_column);
                let side_node_door = define_door_side(node_bfs.0, last_row, last_column);

                let start_node_key = (vec![(start_node_bfs.0.1, start_node_bfs.0.2)], start_node_door);
                let start_node_conn = (vec![(node_bfs.0.1, node_bfs.0.2)], side_node_door, node_bfs.1);
                add_to_graph(&mut graph, start_node_key, start_node_conn);
            }

            for side in sides.iter().flatten() {
                if visited.contains(side) || matrix[side.1][side.2] == '#' {
                    continue;
                }

                visited.insert(*side);
                queue.push_back((*side, node_bfs.1 + 1));
            }
        }
    }

    graph
}

/// Adds an outgoing connection, creating the source entry if needed.
fn add_to_graph(graph: &mut Graph, graph_key: GraphKey, graph_conn: GraphConnection) {
    graph.entry(graph_key)
        .and_modify(|v| v.push(graph_conn.clone()))
        .or_insert(vec![graph_conn]);
}

/// Returns the doorway direction, checking the top, bottom, left, and right edges in that order.
/// Panics if the node lies on no boundary.
fn define_door_side(node: Node, last_row: usize, last_column: usize) -> char {
    if node.1 == 0 {
        return 'U';
    } else if node.1 == last_row {
        return 'D';
    } else if node.2 == 0 {
        return 'L'
    } else if node.2 == last_column {
        return 'R'
    }
    panic!();
}

/// Collects `.` cells from all four edges, pairing each with a path length of 1.
/// Cells on multiple edges appear more than once.
fn find_all_start_node(matrix: &Matrix) -> Vec<NodeBFS> {
    let mut start_node_list: Vec<(Node, usize)> = Vec::new();

    // Find left side door
    matrix.iter().enumerate()
        .filter(|(_, row)| row[0] == '.' )
        .map(|(ri, row)| (row[0], ri, 0))
        .for_each(|v| start_node_list.push((v, 1)));

    // Find right side door
    matrix.iter().enumerate()
        .filter(|(_, row)| row[row.len()-1] == '.' )
        .map(|(ri, row)| (row[row.len()-1], ri, row.len()-1))
        .for_each(|v| start_node_list.push((v, 1)));

    // Find top side door
    matrix[0].iter().enumerate()
        .filter(|(_, item)| **item == '.' )
        .map(|(ci, &item)| (item, 0, ci))
        .for_each(|v| start_node_list.push((v, 1)));

    // Find botton side door
    matrix[matrix.len()-1].iter().enumerate()
        .filter(|(_, item)| **item == '.' )
        .map(|(ci, &item)| (item, matrix.len()-1, ci))
        .for_each(|v| start_node_list.push((v, 1)));

    start_node_list
}

/// Returns adjacent cells in left, up, right, and down order.
/// A position outside the matrix yields `None`.
fn get_sides(matrix: &Matrix, node: Node) -> [Option<Node>; 4] {
    [
        if node.2 > 0  { Some((matrix[node.1][node.2-1], node.1, node.2-1)) } else { None },
        if node.1 > 0  { Some((matrix[node.1-1][node.2], node.1-1, node.2)) } else { None },
        if node.2 < matrix[0].len()-1 { Some((matrix[node.1][node.2+1], node.1, node.2+1)) } else { None },
        if node.1 < matrix.len()-1  { Some((matrix[node.1+1][node.2], node.1+1, node.2)) } else { None },
    ]
}

/// Parses room definitions into a map keyed by room name.
/// Each entry stores the name, recursive-mode matrix, and mundane-mode matrix.
fn read_lines(file: File) -> Rooms {
    let mut rooms = Rooms::new();

    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    while let Some(Ok(line))  = lines.next() {
        if line.contains("Room ") {
            let _ = lines.next();

            let mut recursive_mode_matrix = Matrix::new();
            while let Some(Ok(row)) = lines.next() && !row.is_empty() {
                recursive_mode_matrix.push(row.chars().collect());
            }

            let mut mundane_mode_matrix = Matrix::new();
            while let Some(Ok(row)) = lines.next() && !row.is_empty() {
                mundane_mode_matrix.push(row.chars().collect());
            }

            let room = line.chars().nth(6).unwrap();
            rooms.insert(room, (room, recursive_mode_matrix, mundane_mode_matrix));
        }
    }

    rooms
}