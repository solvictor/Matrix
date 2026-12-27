use matrix::vector::{Vector, cross_product};

fn main() {
    println!("=== Ex06: Cross Product ===");

    // Right-hand rule and anti-commutativity
    let x = Vector::from([1., 0., 0.]);
    let y = Vector::from([0., 1., 0.]);
    let z = cross_product(&x, &y);
    let neg_z = cross_product(&y, &x);
    assert_eq!(z, Vector::from([0., 0., 1.]));
    assert_eq!(neg_z, Vector::from([0., 0., -1.]));
    println!("Right-hand rule (x x y = +z): {z}");
    println!("Flipped order   (y x x = -z): {neg_z}");

    // Length equals parallelogram area; result is perpendicular to both
    let u = Vector::from([3., 0., 0.]);
    let v = Vector::from([0., 4., 0.]);
    let normal = cross_product(&u, &v);
    assert_eq!(normal.norm(), 12.);
    assert_eq!(normal.dot(&u), 0.);
    assert_eq!(normal.dot(&v), 0.);
    println!(
        "Normal to 3x4 rectangle (length = area = {}): {normal}",
        normal.norm()
    );

    // Parallel vectors have zero area
    let a = Vector::from([1., 2., 3.]);
    let b = Vector::from([2., 4., 6.]);
    let zero_area = cross_product(&a, &b);
    assert_eq!(zero_area, Vector::from([0., 0., 0.]));
    println!("Parallel vectors (zero parallelogram area): {zero_area}");
}
