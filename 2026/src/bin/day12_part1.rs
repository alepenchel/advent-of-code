use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;
use std::sync::atomic::{AtomicUsize, Ordering};
use year_2026::print_matrix;
// https://adventofcode.com/2026/day/1

type Matrix = Vec<Vec<char>>;
type Room = (char, Matrix, Matrix);
type Rooms = HashMap<char, Room>;

static DEPLOY_COUNTER: AtomicUsize = AtomicUsize::new(0);
const MAX_DEPLOY_FOR_TEST: usize = 625usize;
const MAX_DEPTH: usize = 2usize;
// const MAX_DEPLOY_FOR_TEST: usize = 152_587_890_625_usize;
// const MAX_DEPTH: usize = 8usize;


fn main() {
    let file = fs::File::open("./2026/input_files/day12_test.txt").unwrap();
    let reader = io::BufReader::new(file);

    let mut rooms: Rooms = Rooms::new();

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

    deploy_room_to_memory(&rooms);

    // let start_room = &rooms[&'T'];
    // let _ = perform_recursive_expansion(&rooms, start_room, 1);
}

fn deploy_room_to_memory(rooms: &Rooms) {
    let mut mapped_room: HashMap<char, (Matrix, Matrix)> = HashMap::new();

    for room in rooms {
        println!("-- ROOM: {}", room.0);
        let mapped =  map_room(room.1, rooms);
        mapped_room.insert(*room.0, mapped);

        // let mut matrix = vec![Vec::new(); 25];
        //
        // for (ri, row) in room.1.1.iter().enumerate() {
        //     matrix.push(Vec::new());
        //     for item in row {
        //         let mut mri = ri * 5;
        //         for mundane_row in &rooms[item].2 {
        //             for &mundane_item in mundane_row {
        //                 matrix[mri].push(mundane_item);
        //             }
        //             mri += 1;
        //         }
        //     }
        // }

        // print_matrix(&matrix);
    }
}

fn map_room(room: &Room, rooms: &Rooms) -> (Matrix, Matrix) {
    let mut new_recursive_matrix = vec![Vec::new(); 25]; //FIXME: change 25 to room_column_size^2
    let mut new_deployed_matrix = vec![Vec::new(); 25];

    for (ri, row) in room.1.iter().enumerate() {
        new_recursive_matrix.push(Vec::new());
        new_deployed_matrix.push(Vec::new());
        for item in row {
            map_recursive_room(ri, item, rooms, &mut new_recursive_matrix);
            map_deployed_room(ri, item, rooms, &mut new_deployed_matrix);
        }
    }

    print_matrix(&new_recursive_matrix);
    print_matrix(&new_deployed_matrix);

    (new_deployed_matrix, new_recursive_matrix)
}

fn map_recursive_room(ri:usize, item: &char, rooms: &Rooms, new_matrix: &mut Matrix) {
    let mut mri = ri * 5; //FIXME: change 5 to room_colum_size
    for mundane_row in &rooms[item].1 {
        for &mundane_item in mundane_row {
            new_matrix[mri].push(mundane_item);
        }
        mri += 1;
    }
}

fn map_deployed_room(ri:usize, item: &char, rooms: &Rooms, new_matrix: &mut Matrix) {
    let mut mri = ri * 5; //FIXME: change 5 to room_colum_size
    for mundane_row in &rooms[item].2 {
        for &mundane_item in mundane_row {
            new_matrix[mri].push(mundane_item);
        }
        mri += 1;
    }
}

fn perform_recursive_expansion<'a>(rooms: &'a Rooms, room: &'a Room, depth: usize) -> &'a Room {
    // print_matrix(&room.1);
    // print_matrix(&room.2);

    if depth <= MAX_DEPTH {
        for row in &room.1 {
            for item in row {
                let next_room = &rooms[item];
                 perform_recursive_expansion(rooms, next_room, depth + 1);
                 if DEPLOY_COUNTER.load(Ordering::Relaxed) >= MAX_DEPLOY_FOR_TEST {
                     return room;
                 }
            }
        }
    } else if depth == MAX_DEPTH + 1 {
        // print_matrix(&room.1);
        let _ = deploy_room(rooms, room);
    }

    room
}

fn deploy_room<'a>(rooms: &Rooms, room: &'a Room) -> &'a Room {
    // let _ = write_matrix(&room.2, DEPLOY_COUNTER.load(Ordering::Relaxed));

    DEPLOY_COUNTER.fetch_add(1, Ordering::Relaxed);

    // println!("Room deployed {} | {}", room.0, DEPLOY_COUNTER.load(Ordering::Relaxed));
    // print_matrix(&room.2);

    room
}

fn write_matrix(
    matrix: &Matrix,
    index: usize,
) -> std::io::Result<()> {
    use std::fs::OpenOptions;
    use std::io::{Seek, SeekFrom, Write};

    const BLOCK_SIZE: usize = 5;
    const REGION_SIZE: usize = 25;
    const WIDTH: usize = 125;

    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open("./2026/input_files/output.txt")?;

    if index == 0 {
        file.set_len(0)?;

        for _ in 0..WIDTH {
            writeln!(file, "{}", ".".repeat(WIDTH))?;
        }
    }

    let region_index = index / 25;
    let local_index = index % 25;

    let x = (region_index % 5) * REGION_SIZE
        + (local_index % 5) * BLOCK_SIZE;

    let y = (region_index / 5) * REGION_SIZE
        + (local_index / 5) * BLOCK_SIZE;

    for (dy, row) in matrix.iter().enumerate() {
        let offset = (y + dy) * (WIDTH + 1) + x;

        file.seek(SeekFrom::Start(offset as u64))?;

        for value in row {
            write!(file, "{}", value)?;
        }
    }

    Ok(())
}