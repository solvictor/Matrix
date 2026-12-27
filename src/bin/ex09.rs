use matrix::{matrix::Matrix, vector::Vector};

fn main() {
    println!("=== Ex09: Transpose ===");

    // Adjoint property: (A * u) . v == u . (A^T * v)
    let a = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
    let at = a.transpose();
    let u = Vector::from([1., -2., 3.]);
    let v = Vector::from([4., 5.]);
    assert_eq!((a.clone() * u.clone()).dot(&v), u.dot(&(at.clone() * v)));
    assert_eq!(at.transpose(), a);
    println!("A (2x3) transposed to A^T (3x2):\n{at}");
    println!("Adjoint identity holds: (A*u) . v == u . (A^T*v)");

    // For a rotation, transpose equals inverse
    let rot90 = Matrix::from([[0., -1.], [1., 0.]]);
    let inv_rot = rot90.transpose();
    assert_eq!(inv_rot.clone() * rot90, Matrix::from([[1., 0.], [0., 1.]]));
    println!("90 deg rotation transpose (rotates -90 deg back):\n{inv_rot}");
}
