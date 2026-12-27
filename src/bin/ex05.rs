use matrix::{
    assert_approx_eq,
    vector::{Vector, angle_cos},
};

fn main() {
    println!("=== Ex05: Cosine ===");

    let x = Vector::from([1., 0.]);
    let y = Vector::from([0., 1.]);
    let diag = Vector::from([1., 1.]);

    // Same direction (0 deg)
    let parallel = angle_cos(&Vector::from([1., 2.]), &Vector::from([10., 20.]));
    // 45 degrees
    let deg45 = angle_cos(&x, &diag);
    // Perpendicular (90 deg)
    let perp = angle_cos(&x, &y);
    // Opposite direction (180 deg)
    let opposite = angle_cos(&diag, &Vector::from([-3., -3.]));

    assert_approx_eq!(parallel, 1., 1e-6);
    assert_approx_eq!(deg45, f64::powf(2., -0.5), 1e-6);
    assert_approx_eq!(perp, 0., 1e-6);
    assert_approx_eq!(opposite, -1., 1e-6);

    println!("0 deg   (same direction, any length): {parallel}");
    println!("45 deg  (x-axis to diagonal (1, 1)):  {deg45}");
    println!("90 deg  (perpendicular x & y):        {perp}");
    println!("180 deg (opposite direction):         {opposite}");
}
