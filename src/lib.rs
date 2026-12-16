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
    type Real: Zero + Mul<Output = Self::Real> + Div<Output = Self::Real> + Sum + Sqrt + PartialOrd;

    fn abs_sqr(self) -> Self::Real;

    fn abs(self) -> Self::Real;

    fn real_part(self) -> Self::Real;

    fn conj(self) -> Self;
}

macro_rules! impl_field {
    ( $($t:ty),+ ) => {
        $(
            impl Zero for $t {
                const ZERO: Self = 0.;
            }

            impl One for $t {
                const ONE: Self = 1.;
            }

            impl Sqrt for $t {
                fn sqrt(self) -> Self {
                    self.sqrt()
                }
            }

            impl Field for $t {
                type Real = $t;

                fn abs_sqr(self) -> Self::Real {
                    self * self
                }

                fn abs(self) -> Self::Real {
                    self.abs()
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

impl_field!(f32, f64); // TODO prime field

pub fn lerp<V: Mul<f32, Output = V> + Add<Output = V>>(u: V, v: V, t: f32) -> V {
    u * (1. - t) + v * t
}

pub fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32, 4, 4> {
    let f = 1. / (fov.to_radians() / 2.).tan();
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
    }

    #[test]
    fn test_projection_depth_range() {
        let near = 1.0_f32;
        let far = 1000.0_f32;
        let proj = projection(70.0, 16.0 / 9.0, near, far);

        let near_clip = proj.clone() * Vector::from([0.0, 0.0, -near, 1.0]);
        let far_clip = proj * Vector::from([0.0, 0.0, -far, 1.0]);

        assert_approx_eq!(near_clip.data[2] / near_clip.data[3], 0.0, 1e-6);
        assert_approx_eq!(far_clip.data[2] / far_clip.data[3], 1.0, 1e-6);
    }
}
