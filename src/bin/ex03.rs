use matrix::vector::Vector;

fn main() {
    println!("=== Ex03: Dot Product ===");

    let right = Vector::from([1., 0.]);
    let up = Vector::from([0., 1.]);
    let v = Vector::from([3., 4.]);

    // Projection onto unit axes
    let proj_x = v.dot(&right);
    let proj_y = v.dot(&up);
    assert_eq!(proj_x, 3.);
    assert_eq!(proj_y, 4.);
    println!("Shadow of (3, 4) onto unit x-axis: {proj_x}");
    println!("Shadow of (3, 4) onto unit y-axis: {proj_y}");

    // Sign shows alignment: >0 same, 0 orthogonal, <0 opposite
    let same_dir = Vector::from([3., 0.]).dot(&Vector::from([2., 0.]));
    let orthogonal = right.dot(&up);
    let opposite_dir = Vector::from([3., 0.]).dot(&Vector::from([-2., 0.]));
    assert!(same_dir > 0.);
    assert_eq!(orthogonal, 0.);
    assert!(opposite_dir < 0.);
    println!("Same direction (> 0):      {same_dir}");
    println!("Perpendicular (== 0):      {orthogonal}");
    println!("Opposite direction (< 0):  {opposite_dir}");

    // Self dot product equals squared length
    let norm_sq = v.dot(&v);
    assert_eq!(norm_sq, 25.);
    println!("Squared length of (3, 4):  {norm_sq} (= 5^2)");
}
