use matrix::{
    Complex32, Zero,
    vector::{Vector, angle_cos},
};

fn main() {
    let u = Vector::from([Complex32::new(3.0, 4.0), Complex32::ZERO]);
    let v = Vector::from([Complex32::new(1.0, 2.0), Complex32::new(0.0, 1.0)]);
    let inner_product = u.dot(&v);
    assert_eq!(u.norm(), 5.0);
    assert_eq!(inner_product, Complex32::new(11.0, -2.0));
    let cosine = angle_cos(&u, &v);
    matrix::assert_approx_eq!(cosine, 11.0 / (5.0 * 6.0_f32.sqrt()), 1e-6);
    println!("Complex inner product: {inner_product}");
    println!("Complex vector norm: {}", u.norm());
    println!("Real part of normalized inner product: {cosine}");
}
