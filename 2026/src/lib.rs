pub fn print_matrix<T: ToString>(matrix: &Vec<Vec<T>>) {
    for row in matrix {
        for column in row {
            print!("[{}] ", column.to_string());
        }
        print!(" END");
        println!();
    }
    println!();
}

/// Gauss–Jordan elimination is a row-reduction method that turns a matrix into reduced row
/// echelon form (RREF) using elementary row operations. You use it to solve linear systems
/// directly without back-substitution, check for free variables or inconsistencies, and find
/// matrix inverses.
pub fn gauss_jordan_f64(matrix: &mut Vec<Vec<f64>>, num_variables: usize) {
    let mut pivot_row = 0;

    for column in 0..num_variables {

        // Não existem mais linhas disponíveis
        if pivot_row >= matrix.len() {
            break;
        }

        // Encontrar um pivô diferente de zero
        let Some(row) = find_pivot(matrix, pivot_row, column) else {
            continue;
        };

        // Trocar as linhas
        matrix.swap(row, pivot_row);

        // Normalizar a linha do pivô
        let pivot = matrix[pivot_row][column];

        for j in 0..matrix[pivot_row].len() {
            matrix[pivot_row][j] /= pivot;
        }

        // Eliminar os demais coeficientes da coluna
        for row in 0..matrix.len() {
            if row == pivot_row {
                continue;
            }

            let factor = matrix[row][column];

            if factor == 0f64 {
                continue;
            }

            // Aplicar a operação à linha inteira
            for j in 0..matrix[row].len() {
                matrix[row][j] -= factor * matrix[pivot_row][j];
            }
        }

        pivot_row += 1;
    }
}

fn find_pivot(
    matrix: &Vec<Vec<f64>>,
    pivot_row: usize,
    column: usize,
) -> Option<usize> {
    for row in pivot_row..matrix.len() {
        if matrix[row][column] != 0f64 {
            return Some(row);
        }
    }
    None
}