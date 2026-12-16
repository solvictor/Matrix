use matrix::vector::Vector;

fn main() {
    let u = Vector::from([3.0_f32, -4.0]);
    assert_eq!(u.norm_1(), 7.0);
    assert_eq!(u.norm(), 5.0);
    assert_eq!(u.norm_inf(), 4.0);
    println!("L1 norm: {}", u.norm_1());
    println!("L2 norm: {}", u.norm());
    println!("L-infinity norm: {}", u.norm_inf());
}
