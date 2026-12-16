use matrix::matrix::Matrix;

fn main() {
    let a = Matrix::from([[2.0_f32, -5.0, 0.0], [4.0, 3.0, 7.0], [-2.0, 3.0, 4.0]]);
    let result = a.trace();
    assert_eq!(result, 9.0);
    println!("Trace: {result}");
}
