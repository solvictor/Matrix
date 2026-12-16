use matrix::matrix::Matrix;

fn main() {
    let a = Matrix::from([[4.0_f32, 7.0], [2.0, 6.0]]);
    let inverse = a.inverse().expect("the sample matrix must be invertible");
    let identity = a * inverse.clone();
    for row in 0..2 {
        for col in 0..2 {
            let expected = if row == col { 1.0 } else { 0.0 };
            matrix::assert_approx_eq!(identity[(row, col)], expected, 1e-5);
        }
    }

    let singular = Matrix::from([[1.0_f32, 2.0], [2.0, 4.0]]);
    assert!(singular.inverse().is_err());
    println!("Inverse:\n{inverse}");
    println!("Singular matrix correctly reports no inverse");
}
