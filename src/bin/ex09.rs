use matrix::matrix::Matrix;

fn main() {
    let a = Matrix::from([[1.0_f32, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    let transposed = a.transpose();
    assert_eq!(
        transposed,
        Matrix::from([[1.0, 4.0], [2.0, 5.0], [3.0, 6.0]])
    );
    println!("Transpose:\n{transposed}");
}
