use matrix::{lerp, matrix::Matrix, vector::Vector};

fn main() {
    assert_eq!(lerp(0.0_f32, 1.0, 0.5), 0.5);

    let u = Vector::from([2.0_f32, 1.0]);
    let v = Vector::from([4.0_f32, 2.0]);
    let vector_result = lerp(u, v, 0.3);
    matrix::assert_approx_eq!(vector_result.data[0], 2.6, 1e-6);
    matrix::assert_approx_eq!(vector_result.data[1], 1.3, 1e-6);

    let a = Matrix::from([[2.0_f32, 1.0], [3.0, 4.0]]);
    let b = Matrix::from([[20.0_f32, 10.0], [30.0, 40.0]]);
    let matrix_result = lerp(a, b, 0.5);
    assert_eq!(matrix_result, Matrix::from([[11.0, 5.5], [16.5, 22.0]]));
    println!("Scalar interpolation: {}", lerp(0.0_f32, 1.0, 0.5));
    println!("Vector interpolation:\n{vector_result}");
    println!("Matrix interpolation:\n{matrix_result}");
}
