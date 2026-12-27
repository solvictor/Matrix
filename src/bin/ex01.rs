use matrix::vector::{Vector, linear_combination};

fn main() {
    println!("=== Ex01: Linear Combination ===");

    // Standard basis coordinates
    let e1 = Vector::from([1., 0., 0.]);
    let e2 = Vector::from([0., 1., 0.]);
    let e3 = Vector::from([0., 0., 1.]);
    let point = linear_combination(&[e1, e2, e3], &[3., -2., 5.]);
    assert_eq!(point, Vector::from([3., -2., 5.]));
    println!("Standard basis 3*e1 - 2*e2 + 5*e3: {point}");

    // Rotated basis spanning the same plane
    let b1 = Vector::from([1., 1.]);
    let b2 = Vector::from([-1., 1.]);
    let up = linear_combination(&[b1, b2], &[2., 2.]);
    assert_eq!(up, Vector::from([0., 4.]));
    println!("Diagonal basis 2*(1,1) + 2*(-1,1) reaches pure vertical: {up}");

    // Collinear vectors stay on a 1D line
    let v1 = Vector::from([1., 2.]);
    let v2 = Vector::from([2., 4.]);
    let on_line = linear_combination(&[v1, v2], &[3., -1.]);
    assert_eq!(on_line, Vector::from([1., 2.]));
    assert_eq!(on_line.data[1], 2. * on_line.data[0]);
    println!("Collinear combination stays on line y = 2x: {on_line}");
}
