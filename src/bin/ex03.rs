use matrix::vector::Vector;

fn main() {
    let u = Vector::from([-1.0_f32, 6.0]);
    let v = Vector::from([3.0_f32, 2.0]);
    let result = u.dot(&v);
    assert_eq!(result, 9.0);
    println!("Dot product: {result}");
}
