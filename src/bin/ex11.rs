use matrix::{assert_approx_eq, matrix::Matrix};

fn main() {
    println!("=== Ex11: Determinant ===");

    // Scaling: area multiplied by 6
    let scale = Matrix::from([[3., 0.], [0., 2.]]);
    assert_eq!(scale.determinant(), 6.);
    println!(
        "Scale (3x, 2y) -> area x6:             det = {}",
        scale.determinant()
    );

    // Shear: preserves area
    let shear = Matrix::from([[1., 4.], [0., 1.]]);
    assert_eq!(shear.determinant(), 1.);
    println!(
        "Pure shear -> area preserved:          det = {}",
        shear.determinant()
    );

    // Rotation: preserves area and orientation
    let rot90 = Matrix::from([[0., -1.], [1., 0.]]);
    assert_eq!(rot90.determinant(), 1.);
    println!(
        "Rotation -> area & orientation kept:   det = {}",
        rot90.determinant()
    );

    // Reflection: flips orientation (negative determinant)
    let reflect = Matrix::from([[1., 0.], [0., -1.]]);
    assert_eq!(reflect.determinant(), -1.);
    println!(
        "Reflection -> flips orientation:       det = {}",
        reflect.determinant()
    );

    // Projection: collapses 2D to 1D (zero area, singular)
    let project_x = Matrix::from([[1., 0.], [0., 0.]]);
    assert_eq!(project_x.determinant(), 0.);
    println!(
        "Projection -> space collapses (0 area): det = {}",
        project_x.determinant()
    );

    // Multiplicative under composition
    let composed = (scale.clone() * reflect.clone()).determinant();
    assert_approx_eq!(composed, scale.determinant() * reflect.determinant(), 1e-5);
    println!("Composition det(scale * reflect) = {composed} (6 * -1)");
}
