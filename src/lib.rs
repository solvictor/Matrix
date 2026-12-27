#[macro_export]
macro_rules! assert_approx_eq {
    ($left:expr, $right:expr, $eps:expr $(,)?) => {{
        let (left, right, eps) = ($left, $right, $eps);
        let diff = $crate::Field::abs(left - right);
        assert!(
            diff < eps,
            "assertion failed: `(left ~= right)`\n  left: `{left:?}`\n right: `{right:?}`\n  diff: `{diff:?}`\n   eps: `{eps:?}`"
        );
    }};
}

// TODO Check complexities

pub mod complex;
pub mod matrix;
pub mod vector;

use crate::matrix::Matrix;
pub use complex::{Complex, Complex32, Complex64};
use std::{fmt::Debug, iter::Sum, ops::*};

pub trait Zero: PartialEq + Sized {
    const ZERO: Self;

    fn is_zero(&self) -> bool {
        *self == Self::ZERO
    }
}

pub trait One {
    const ONE: Self;
}

pub trait Sqrt {
    fn sqrt(self) -> Self;
}

pub trait Field:
    Add<Output = Self>
    + AddAssign
    + Sub<Output = Self>
    + SubAssign
    + Mul<Output = Self>
    + MulAssign
    + Div<Output = Self>
    + DivAssign
    + Neg<Output = Self>
    + Sum<Self>
    + Zero
    + One
    + Sqrt
    + Debug
    + PartialEq
    + Copy
{
    type Real: Zero
        + Mul<Output = Self::Real>
        + Div<Output = Self::Real>
        + Sum
        + Sqrt
        + PartialOrd
        + Copy;

    const EPS: Self::Real;

    fn abs_sqr(self) -> Self::Real;

    fn abs(self) -> Self::Real;

    fn real_part(self) -> Self::Real;

    fn conj(self) -> Self;
}

macro_rules! impl_field {
    ( $($t:ty => $eps:expr),+ ) => {
        $(
            impl Zero for $t {
                const ZERO: Self = 0.;
            }

            impl One for $t {
                const ONE: Self = 1.;
            }

            impl Sqrt for $t {
                fn sqrt(self) -> Self {
                    self.powf(0.5)
                }
            }

            impl Field for $t {
                type Real = $t;
                const EPS: Self::Real = $eps;

                fn abs_sqr(self) -> Self::Real {
                    self * self
                }

                fn abs(self) -> Self::Real {
                    if self < 0. { -self } else { self }
                }

                fn real_part(self) -> Self::Real {
                    self
                }

                fn conj(self) -> Self {
                    self
                }
            }
        )+
    };
}

impl_field!(f32 => 1e-5, f64 => 1e-12);

pub fn lerp<V: Mul<f32, Output = V> + Add<Output = V>>(u: V, v: V, t: f32) -> V {
    u * (1. - t) + v * t
}

pub fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32, 4, 4> {
    let f = 1. / (fov * (std::f32::consts::PI / 360.)).tan();
    [
        [f / ratio, 0., 0., 0.],
        [0., f, 0., 0.],
        [0., 0., far / (near - far), (near * far) / (near - far)],
        [0., 0., -1., 0.],
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use crate::{matrix::Matrix, vector::Vector};

    use super::*;

    #[test]
    fn test_lerp() {
        assert_eq!(lerp(0., 1., 0.), 0.);

        assert_eq!(lerp(0., 1., 1.), 1.);

        assert_eq!(lerp(0., 1., 0.5), 0.5);

        assert_eq!(lerp(21., 42., 0.3), 27.3);

        assert_eq!(
            lerp(Vector::from([2., 1.]), Vector::from([4., 2.]), 0.3),
            Vector::from([2.6, 1.3])
        );

        assert_eq!(
            lerp(
                Matrix::from([[2., 1.], [3., 4.]]),
                Matrix::from([[20., 10.], [30., 40.]]),
                0.5
            ),
            Matrix::from([[11., 5.5], [16.5, 22.]])
        );

        assert_eq!(
            lerp(Complex32::new(0., 2.), Complex32::new(4., 6.), 0.5),
            Complex32::new(2., 4.)
        );

        assert_eq!(
            lerp(
                Vector::from([Complex32::new(0., 2.), Complex32::new(2., 0.)]),
                Vector::from([Complex32::new(4., 6.), Complex32::new(6., 4.)]),
                0.5
            ),
            Vector::from([Complex32::new(2., 4.), Complex32::new(4., 2.)])
        );

        assert_eq!(
            lerp(
                Matrix::from([
                    [Complex32::new(0., 2.), Complex32::new(2., 0.)],
                    [Complex32::new(4., 2.), Complex32::new(0., 0.)],
                ]),
                Matrix::from([
                    [Complex32::new(4., 6.), Complex32::new(6., 4.)],
                    [Complex32::new(0., 6.), Complex32::new(2., 4.)],
                ]),
                0.5
            ),
            Matrix::from([
                [Complex32::new(2., 4.), Complex32::new(4., 2.)],
                [Complex32::new(2., 4.), Complex32::new(1., 2.)],
            ])
        );
    }

    #[test]
    fn test_projection_depth_range() {
        let near = 1.;
        let far = 1000.;
        let proj = projection(70., 16. / 9., near, far);

        let near_clip = proj.clone() * Vector::from([0., 0., -near, 1.]);
        let far_clip = proj * Vector::from([0., 0., -far, 1.]);

        assert_approx_eq!(near_clip.data[2] / near_clip.data[3], 0., 1e-6);
        assert_approx_eq!(far_clip.data[2] / far_clip.data[3], 1., 1e-6);
    }
}
