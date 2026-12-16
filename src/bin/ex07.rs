use matrix::{matrix::Matrix, vector::Vector};

fn main() {
    let transform = Matrix::from([[2.0_f32, -2.0], [-2.0, 2.0]]);
    let vector = Vector::from([4.0_f32, 2.0]);
    let transformed = transform.clone() * vector;
    assert_eq!(transformed, Vector::from([4.0, -4.0]));

    let a = Matrix::from([[3.0_f32, -5.0], [6.0, 8.0]]);
    let b = Matrix::from([[2.0_f32, 1.0], [4.0, 2.0]]);
    let product = a * b;
    assert_eq!(product, Matrix::from([[-14.0, -7.0], [44.0, 22.0]]));
    println!("Matrix-vector product:\n{transformed}");
    println!("Matrix-matrix product:\n{product}");
}
