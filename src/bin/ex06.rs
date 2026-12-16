use matrix::vector::{Vector, cross_product};

fn main() {
    let u = Vector::from([1.0_f32, 2.0, 3.0]);
    let v = Vector::from([4.0_f32, 5.0, 6.0]);
    let result = cross_product(&u, &v);
    assert_eq!(result, Vector::from([-3.0, 6.0, -3.0]));
    println!("Cross product:\n{result}");
}
