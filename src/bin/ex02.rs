use matrix::{assert_approx_eq, lerp, matrix::Matrix, vector::Vector};

fn main() {
    println!("=== Ex02: Linear Interpolation ===");

    // Slide along the line from A to B
    let a = Vector::from([0., 0.]);
    let b = Vector::from([4., 2.]);

    let start = lerp(a.clone(), b.clone(), 0.);
    let quarter = lerp(a.clone(), b.clone(), 0.25);
    let midpoint = lerp(a.clone(), b.clone(), 0.5);
    let end = lerp(a.clone(), b.clone(), 1.);
    // Extrapolate past B
    let beyond = lerp(a, b, 1.5);

    assert_eq!(start, Vector::from([0., 0.]));
    assert_eq!(quarter, Vector::from([1., 0.5]));
    assert_eq!(midpoint, Vector::from([2., 1.]));
    assert_eq!(end, Vector::from([4., 2.]));
    assert_eq!(beyond, Vector::from([6., 3.]));
    assert_approx_eq!(lerp(21., 42., 0.3), 27.3, 1e-6);

    println!("t = 0.00 (start A):      {start}");
    println!("t = 0.25 (quarter way):  {quarter}");
    println!("t = 0.50 (midpoint):     {midpoint}");
    println!("t = 1.00 (end B):        {end}");
    println!("t = 1.50 (ray past B):   {beyond}");

    // Interpolate between two scaling matrices
    let identity = Matrix::from([[1., 0.], [0., 1.]]);
    let scale3 = Matrix::from([[3., 0.], [0., 3.]]);
    let halfway = lerp(identity, scale3, 0.5);
    assert_eq!(halfway, Matrix::from([[2., 0.], [0., 2.]]));
    println!("Matrix lerp halfway between I and 3I:\n{halfway}");
}
