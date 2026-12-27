use matrix::{assert_approx_eq, matrix::Matrix, vector::Vector};

fn main() {
    println!("=== Ex07: Linear Maps & Matrix Composition ===");

    // 90 deg CCW rotation
    let rot90 = Matrix::from([[0., -1.], [1., 0.]]);
    // Horizontal shear
    let shear = Matrix::from([[1., 1.], [0., 1.]]);

    let v = Vector::from([3., 2.]);
    let rotated = rot90.clone() * v.clone();
    assert_eq!(rotated, Vector::from([-2., 3.]));
    assert_approx_eq!(rotated.norm(), v.norm(), 1e-6);
    println!("Rotate (3, 2) by 90 deg CCW (length preserved): {rotated}");

    // Composition: apply shear first, then rotate
    let rot_after_shear = rot90.clone() * shear.clone();
    let step_by_step = rot90.clone() * (shear.clone() * v.clone());
    let composed = rot_after_shear.clone() * v.clone();
    assert_eq!(composed, step_by_step);
    println!("(Rot * Shear) * v == Rot * (Shear * v): {composed}");

    // Multiplication is not commutative
    let shear_after_rot = shear * rot90;
    assert_ne!(rot_after_shear, shear_after_rot);
    println!("Rot * Shear:\n{rot_after_shear}");
    println!("Shear * Rot (different!):\n{shear_after_rot}");
}
