use crate::{Field, Sqrt as _, Zero};
use std::array;
use std::fmt::Display;
use std::{fmt::Debug, ops::*};

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Vector<K: Field, const N: usize> {
    pub data: [K; N],
}

impl<K: Field, const N: usize> Add for Vector<K, N> {
    type Output = Vector<K, N>;

    fn add(self, rhs: Self) -> Self::Output {
        array::from_fn(|i| self.data[i] + rhs.data[i]).into()
    }
}

impl<K: Field, const N: usize> Sub for Vector<K, N> {
    type Output = Vector<K, N>;

    fn sub(self, rhs: Self) -> Self::Output {
        array::from_fn(|i| self.data[i] - rhs.data[i]).into()
    }
}

impl<K: Field, const N: usize> Mul<K> for Vector<K, N> {
    type Output = Vector<K, N>;

    fn mul(self, rhs: K) -> Self::Output {
        array::from_fn(|i| self.data[i] * rhs).into()
    }
}

impl<K: Field, const N: usize> Vector<K, N> {
    fn dot(&self, v: &Self) -> K {
        self.data
            .iter()
            .zip(&v.data)
            .map(|(&a, &b)| a * b.conj())
            .sum()
    }

    #[allow(dead_code)]
    fn norm_1(&self) -> K::Real {
        self.data.iter().map(|&x| x.abs()).sum()
    }

    fn norm(&self) -> K::Real {
        self.data
            .iter()
            .map(|&x| x.abs_sqr())
            .sum::<K::Real>()
            .sqrt()
    }

    #[allow(dead_code)]
    fn norm_inf(&self) -> K::Real {
        self.data
            .iter()
            .map(|&x| x.abs())
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(K::Real::ZERO)
    }
}

impl<K: Field, const N: usize> Zero for Vector<K, N> {
    const ZERO: Self = Self { data: [K::ZERO; N] };
}

impl<K: Field, const N: usize> From<[K; N]> for Vector<K, N> {
    fn from(value: [K; N]) -> Self {
        Self { data: value }
    }
}

impl<K: Field, const N: usize> Display for Vector<K, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("Vector {{ {:?} }}\n", self.data))
    }
}

#[allow(dead_code)]
fn linear_combination<K: Field, const N: usize>(u: &[Vector<K, N>], coefs: &[K]) -> Vector<K, N> {
    assert_eq!(
        u.len(),
        coefs.len(),
        "Number of vectors and coefficients must match"
    );

    array::from_fn(|i| u.iter().zip(coefs).map(|(v, &c)| v.data[i] * c).sum()).into()
}

#[allow(dead_code)]
fn angle_cos<K: Field, const N: usize>(u: &Vector<K, N>, v: &Vector<K, N>) -> K::Real {
    let norm_u = u.norm();
    let norm_v = v.norm();

    if norm_u == K::Real::ZERO || norm_v == K::Real::ZERO {
        panic!("One or both vectors are zero");
    }

    u.dot(v).real_part() / (norm_u * norm_v)
}

#[allow(dead_code)]
fn cross_product<K: Field>(u: &Vector<K, 3>, v: &Vector<K, 3>) -> Vector<K, 3> {
    [
        u.data[1] * v.data[2] - u.data[2] * v.data[1],
        u.data[2] * v.data[0] - u.data[0] * v.data[2],
        u.data[0] * v.data[1] - u.data[1] * v.data[0],
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector() {
        let vec1 = Vector::from([1., 2., 3.]);
        let vec2 = Vector::from([3., 2., 1.]);

        assert_eq!(vec1.clone() + vec2.clone(), [4., 4., 4.].into());
        assert_eq!(vec1.clone() - vec2.clone(), [-2., 0., 2.].into());
        assert_eq!(vec1 * 5., [5., 10., 15.].into());
    }

    #[test]
    fn test_comb() {
        let e1 = Vector::from([1., 0., 0.]);
        let e2 = Vector::from([0., 1., 0.]);
        let e3 = Vector::from([0., 0., 1.]);

        let v1 = Vector::from([1., 2., 3.]);
        let v2 = Vector::from([0., 10., -100.]);

        assert_eq!(
            linear_combination(&[e1, e2, e3], &[10., -2., 0.5]),
            [10., -2., 0.5].into()
        );

        assert_eq!(
            linear_combination(&[v1, v2], &[10., -2.]),
            [10., 0., 230.].into()
        );
    }

    #[test]
    #[should_panic]
    fn test_invalid_comb() {
        let e1 = Vector::from([1., 0., 0.]);
        let e2 = Vector::from([0., 1., 0.]);
        let e3 = Vector::from([0., 0., 1.]);

        let _ = linear_combination(&[e1.clone(), e2.clone(), e3.clone()], &[10., -2.]);
        let _ = linear_combination(&[e1.clone(), e2.clone()], &[10., -2., 0.5]);
    }

    #[test]
    fn test_dot() {
        let u = Vector::from([0., 0.]);
        let v = Vector::from([1., 1.]);

        assert_eq!(u.dot(&v), 0.);

        let u = Vector::from([1., 1.]);
        let v = Vector::from([1., 1.]);

        assert_eq!(u.dot(&v), 2.);

        let u = Vector::from([-1., 6.]);
        let v = Vector::from([3., 2.]);

        assert_eq!(u.dot(&v), 9.);
    }

    #[test]
    fn test_norm() {
        let u = Vector::from([0., 0., 0.]);
        assert_eq!([u.norm_1(), u.norm(), u.norm_inf()], [0., 0., 0.]);

        let u = Vector::from([1., 2., 3.]);
        assert_eq!(u.norm_1(), 6.);
        assert_approx_eq!(u.norm(), 3.7416573867739413, 1e-12);
        assert_eq!(u.norm_inf(), 3.);

        let u = Vector::from([-1., -2.]);
        assert_eq!(u.norm_1(), 3.);
        assert_approx_eq!(u.norm(), 2.23606797749979, 1e-12);
        assert_eq!(u.norm_inf(), 2.);
    }

    #[test]
    fn test_cos() {
        let u = Vector::from([1., 0.]);
        let v = Vector::from([1., 0.]);
        assert_approx_eq!(angle_cos(&u, &v), 1.0, 1e-12);

        let u = Vector::from([1., 0.]);
        let v = Vector::from([0., 1.]);
        assert_approx_eq!(angle_cos(&u, &v), 0.0, 1e-12);

        let u = Vector::from([-1., 1.]);
        let v = Vector::from([1., -1.]);
        assert_approx_eq!(angle_cos(&u, &v), -1.0, 1e-12);

        let u = Vector::from([2., 1.]);
        let v = Vector::from([4., 2.]);
        assert_approx_eq!(angle_cos(&u, &v), 1.0, 1e-12);

        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        assert_approx_eq!(angle_cos(&u, &v), 0.97463185, 1e-8);
    }

    #[test]
    fn test_cross_product() {
        let u = Vector::from([0., 0., 1.]);
        let v = Vector::from([1., 0., 0.]);
        assert_eq!(cross_product(&u, &v), [0., 1., 0.].into());

        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        assert_eq!(cross_product(&u, &v), [-3., 6., -3.].into());

        let u = Vector::from([4., 2., -3.]);
        let v = Vector::from([-2., -5., 16.]);
        assert_eq!(cross_product(&u, &v), [17., -58., -16.].into());
    }

    #[test]
    fn test_complex_vector() {
        use crate::{Complex64, One};

        let i = Complex64::new(0., 1.);
        let u = Vector::from([Complex64::new(3., 4.), Complex64::ZERO]);
        assert_eq!(u.norm_1(), 5.);
        assert_eq!(u.norm(), 5.);
        assert_eq!(u.norm_inf(), 5.);

        let v = Vector::from([i, Complex64::new(1., 1.)]);
        // -1 + (1 + i)^2

        assert_eq!(v.dot(&v), Complex64::new(3., 0.));
        assert_approx_eq!(angle_cos(&v, &v), 1.0, 1e-12);

        let a = Vector::from([Complex64::ONE, i]);
        let b = Vector::from([Complex64::ONE, -i]);
        // Hermitian dot: 1*conj(1) + i*conj(-i) = 1 + i*i = 0
        assert_eq!(a.dot(&b), Complex64::ZERO);
        assert_eq!(angle_cos(&a, &b), 0.0);

        let e1 = Vector::from([Complex64::ONE, Complex64::ZERO, Complex64::ZERO]);
        let e2 = Vector::from([Complex64::ZERO, Complex64::ONE, Complex64::ZERO]);
        assert_eq!(
            cross_product(&e1, &e2),
            Vector::from([Complex64::ZERO, Complex64::ZERO, Complex64::ONE])
        );
    }
}
