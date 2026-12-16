use matrix::matrix::Matrix;

fn main() {
    let a = Matrix::from([[1.0_f32, 2.0, 4.0], [3.0, 4.0, 8.0]]);
    let result = a.row_echelon();
    assert_eq!(result, Matrix::from([[1.0, 0.0, 0.0], [0.0, 1.0, 2.0]]));
    println!("Row-echelon form:\n{result}");
}
