fn main() {
    let mut matrix = vec![vec![0;3];3];

    for (ri,row) in matrix.iter_mut().enumerate() {
        print!("|");
        for (ci,column) in row.iter_mut().enumerate() {
            *column += 1;
            if ci > 0 {
                // matrix[ri][ci-1] += 1;
            }
            print!(" {} |", column);
        }
        println!();
    }
}