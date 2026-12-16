use matrix::matrix::Matrix;

fn main() {
    let a = Matrix::from([[8.0_f32, 5.0, -2.0], [4.0, 7.0, 20.0], [7.0, 6.0, 1.0]]);
    let result = a.determinant();
    assert_eq!(result, -174.0);
    println!("Determinant: {result}");
}
