use matrix::vector::Vector;

fn main() {
    println!("=== Ex04: Norms ===");

    // 3-4-5 right triangle
    let v = Vector::from([3., -4.]);
    let l1 = v.norm_1();
    let l2 = v.norm();
    let linf = v.norm_inf();

    assert_eq!(l1, 7.); // Manhattan distance
    assert_eq!(l2, 5.); // Euclidean distance
    assert_eq!(linf, 4.); // Max coordinate
    assert!(linf <= l2 && l2 <= l1);

    println!("For v = (3, -4):");
    println!("  L1 norm   (Manhattan / grid blocks): {l1}");
    println!("  L2 norm   (Euclidean / hypotenuse):  {l2}");
    println!("  Linf norm (max coordinate / king):   {linf}");

    // Triangle inequality
    let u = Vector::from([3., 0.]);
    let w = Vector::from([0., 4.]);
    let direct = (u.clone() + w.clone()).norm();
    let detour = u.norm() + w.norm();
    assert!(direct <= detour);
    println!("Triangle inequality: ||u + w|| = {direct} <= ||u|| + ||w|| = {detour}");
}
