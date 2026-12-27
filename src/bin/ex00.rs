use matrix::{matrix::Matrix, vector::Vector};

fn main() {
    println!("=== Ex00: Add, Subtract, and Scale ===");

    // Addition: tip-to-tail displacement
    let east = Vector::from([3., 0.]);
    let north = Vector::from([0., 4.]);
    let path = east.clone() + north.clone();
    assert_eq!(path, Vector::from([3., 4.]));
    println!("Tip-to-tail addition (east + north): {path}");

    // Subtraction: vector from A to B
    let point_a = Vector::from([1., 2.]);
    let point_b = Vector::from([4., 6.]);
    let a_to_b = point_b.clone() - point_a.clone();
    assert_eq!(a_to_b, Vector::from([3., 4.]));
    assert_eq!(point_a + a_to_b.clone(), point_b);
    println!("Displacement vector (B - A): {a_to_b}");

    // Scaling: stretch or flip along the same line
    let v = Vector::from([2., 1.]);
    let stretched = v.clone() * 2.;
    let reversed = v * -1.;
    assert_eq!(stretched, Vector::from([4., 2.]));
    assert_eq!(reversed, Vector::from([-2., -1.]));
    println!("Stretched by 2x: {stretched}");
    println!("Reversed by -1x: {reversed}");

    // Matrix addition and scaling
    let scale_x = Matrix::from([[2., 0.], [0., 0.]]);
    let scale_y = Matrix::from([[0., 0.], [0., 3.]]);
    let combined = scale_x.clone() + scale_y.clone();
    let probe = Vector::from([4., 5.]);
    assert_eq!(
        combined.clone() * probe.clone(),
        scale_x * probe.clone() + scale_y * probe
    );
    assert_eq!(combined.clone() * 0.5, Matrix::from([[1., 0.], [0., 1.5]]));
    println!("Combined linear map (scale_x + scale_y):\n{combined}");
}
