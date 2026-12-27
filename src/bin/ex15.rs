use matrix::{
    Complex32, One, Zero, assert_approx_eq, lerp,
    matrix::Matrix,
    vector::{Vector, angle_cos, cross_product, linear_combination},
};

fn main() {
    println!("=== Ex15: Complex Vector Spaces ===");

    let i = Complex32::new(0., 1.);

    // Complex scaling: multiplying by i rotates 90 deg CCW
    let phase_vec = Vector::from([Complex32::ONE, i]);
    let rotated_phase = phase_vec.clone() * i;
    assert_eq!(rotated_phase, Vector::from([i, -Complex32::ONE]));
    assert_eq!(
        phase_vec.clone() + rotated_phase.clone(),
        Vector::from([Complex32::new(1., 1.), Complex32::new(-1., 1.)])
    );
    assert_eq!(
        phase_vec.clone() - phase_vec.clone(),
        Vector::from([Complex32::ZERO, Complex32::ZERO])
    );
    println!("Multiplying [1, i] by i rotates each coordinate 90 deg CCW: {rotated_phase}");

    // Linear combination and lerp over C
    let u = Vector::from([Complex32::new(3., 4.), Complex32::ZERO]);
    let v = Vector::from([Complex32::new(1., 2.), i]);
    let comb = linear_combination(&[u.clone(), v.clone()], &[Complex32::ONE, -i]);
    assert_eq!(comb, Vector::from([Complex32::new(5., 3.), Complex32::ONE]));
    let mid_vec = lerp(u.clone(), v.clone(), 0.5);
    assert_eq!(
        mid_vec,
        Vector::from([Complex32::new(2., 3.), Complex32::new(0., 0.5)])
    );
    println!("Complex linear combination: {comb}");
    println!("Complex midpoint lerp:      {mid_vec}");

    // Hermitian dot product and norms
    let imag_unit = Vector::from([i, Complex32::ZERO]);
    assert_eq!(imag_unit.dot(&imag_unit), Complex32::ONE);
    assert_eq!(u.norm_1(), 5.);
    assert_eq!(u.norm(), 5.);
    assert_eq!(u.norm_inf(), 5.);
    println!(
        "Hermitian self-dot <[i, 0], [i, 0]> = {} (real positive length^2)",
        imag_unit.dot(&imag_unit)
    );

    // Orthogonal complex vectors
    let a = Vector::from([Complex32::ONE, i]);
    let b = Vector::from([Complex32::ONE, -i]);
    assert_eq!(a.dot(&b), Complex32::ZERO);
    assert_approx_eq!(angle_cos(&a, &b), 0., 1e-6);
    println!(
        "Orthogonal complex vectors [1, i] and [1, -i]: cos = {}",
        angle_cos(&a, &b)
    );

    // Complex 3D cross product
    let e1 = Vector::from([Complex32::ONE, Complex32::ZERO, Complex32::ZERO]);
    let e2 = Vector::from([Complex32::ZERO, i, Complex32::ZERO]);
    assert_eq!(
        cross_product(&e1, &e2),
        Vector::from([Complex32::ZERO, Complex32::ZERO, i])
    );

    // Unitary matrix: U* * U == I and preserves norm
    let inv_sqrt2 = f32::powf(2., -0.5);
    let unitary = Matrix::from([
        [Complex32::new(inv_sqrt2, 0.), Complex32::new(0., inv_sqrt2)],
        [Complex32::new(0., inv_sqrt2), Complex32::new(inv_sqrt2, 0.)],
    ]);
    let u_star = unitary.transpose();
    let prod = u_star.clone() * unitary.clone();
    for r in 0..2 {
        for c in 0..2 {
            let expected = if r == c {
                Complex32::ONE
            } else {
                Complex32::ZERO
            };
            assert_approx_eq!(prod[(r, c)], expected, 1e-6);
        }
    }
    let transformed = unitary.clone() * v.clone();
    assert_approx_eq!(transformed.norm(), v.norm(), 1e-6);
    println!(
        "Unitary map preserves complex norm: ||U*v|| = {} == ||v|| = {}",
        transformed.norm(),
        v.norm()
    );

    // Matrix operations over C
    let m = Matrix::from([
        [Complex32::new(1., 1.), i],
        [Complex32::ZERO, Complex32::new(2., 0.)],
    ]);
    let lerped_m = lerp(Matrix::<Complex32, 2, 2>::ONE, m.clone(), 0.5);
    assert_eq!(
        lerped_m,
        Matrix::from([
            [Complex32::new(1., 0.5), Complex32::new(0., 0.5)],
            [Complex32::ZERO, Complex32::new(1.5, 0.)],
        ])
    );
    assert_eq!(m.trace(), Complex32::new(3., 1.));
    assert_eq!(m.row_echelon(), Matrix::<Complex32, 2, 2>::ONE);
    assert_approx_eq!(m.determinant(), Complex32::new(2., 2.), 1e-6);
    assert_eq!(m.rank(), 2);

    let inv_m = m.inverse().expect("m must be invertible");
    let check_id = m.clone() * inv_m;
    for r in 0..2 {
        for c in 0..2 {
            let expected = if r == c {
                Complex32::ONE
            } else {
                Complex32::ZERO
            };
            assert_approx_eq!(check_id[(r, c)], expected, 1e-6);
        }
    }

    // Singular complex matrix
    let singular = Matrix::from([[Complex32::ONE, i], [i, -Complex32::ONE]]);
    assert_eq!(singular.rank(), 1);
    assert_eq!(singular.determinant(), Complex32::ZERO);
    assert!(singular.inverse().is_err());
    println!(
        "Complex matrix trace = {}, det = {}, rank = {} (singular rank = {})",
        m.trace(),
        m.determinant(),
        m.rank(),
        singular.rank()
    );
}
