use matrix::{assert_approx_eq, matrix::Matrix, vector::Vector};

fn main() {
    println!("=== Ex12: Inverse ===");

    // Undo a horizontal shear
    let shear = Matrix::from([[1., 2.], [0., 1.]]);
    let unshear = shear.inverse().expect("shear is invertible");
    assert_eq!(unshear, Matrix::from([[1., -2.], [0., 1.]]));
    let v = Vector::from([3., 4.]);
    let roundtrip = unshear.clone() * (shear * v.clone());
    assert_eq!(roundtrip, v);
    println!("Inverse of +2 horizontal shear:\n{unshear}");
    println!("Roundtrip A^-1 * (A * v) recovers original v: {roundtrip}");

    // Solve A * x = b using x = A^-1 * b
    let a = Matrix::from([[4., 7.], [2., 6.]]);
    let b = Vector::from([11., 8.]);
    let a_inv = a.inverse().expect("a is invertible");
    let x = a_inv * b.clone();
    let check = a * x.clone();
    assert_approx_eq!(check.data[0], b.data[0], 1e-5);
    assert_approx_eq!(check.data[1], b.data[1], 1e-5);
    println!("Solving A*x = (11, 8) via x = A^-1 * b: {x}");

    // Singular projection cannot be inverted
    let project_x = Matrix::from([[1., 0.], [0., 0.]]);
    assert!(project_x.inverse().is_err());
    println!("Projection onto x-axis loses y-coordinate -> no inverse (Err)");
}
