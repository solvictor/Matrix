use matrix::{assert_approx_eq, matrix::Matrix};

fn main() {
    println!("=== Ex08: Trace ===");

    // Uniform 3x scaling in 3D
    let scale3 = Matrix::from([[3., 0., 0.], [0., 3., 0.], [0., 0., 3.]]);
    assert_eq!(scale3.trace(), 9.);
    println!("Uniform 3x scaling in 3D:       trace = {}", scale3.trace());

    // Reflection across the x-axis
    let reflect_x = Matrix::from([[1., 0.], [0., -1.]]);
    assert_eq!(reflect_x.trace(), 0.);
    println!(
        "Reflection across x-axis:       trace = {}",
        reflect_x.trace()
    );

    // Pure shear keeps the diagonal unchanged
    let shear = Matrix::from([[1., 5.], [0., 1.]]);
    assert_eq!(shear.trace(), 2.);
    println!("Pure shear (no axis stretch):   trace = {}", shear.trace());

    // Invariant under rotation (change of basis)
    let rot90 = Matrix::from([[0., -1.], [1., 0.]]);
    let stretch = Matrix::from([[4., 1.], [0., 2.]]);
    let rotated_stretch = rot90.clone() * stretch.clone() * rot90.transpose();
    assert_approx_eq!(stretch.trace(), rotated_stretch.trace(), 1e-6);
    println!(
        "Basis invariance: trace(A) = {} == trace(R*A*R^T) = {}",
        stretch.trace(),
        rotated_stretch.trace()
    );
}
