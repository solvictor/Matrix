use matrix::vector::{Vector, angle_cos};

fn main() {
    let u = Vector::from([1.0_f32, 0.0]);
    let v = Vector::from([0.0_f32, 1.0]);
    let cosine = angle_cos(&u, &v);
    matrix::assert_approx_eq!(cosine, 0.0, 1e-6);
    println!("Cosine of the angle: {cosine}");
}
