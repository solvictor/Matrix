mod complex;
mod matrix;
mod vector;

use crate::matrix::Matrix;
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
    + Add
    + Sub<Output = Self>
    + SubAssign
    + Sub
    + Mul<Output = Self>
    + MulAssign
    + Mul
    + Div<Output = Self>
    + DivAssign
    + Div
    + Neg<Output = Self>
    + Sum<Self>
    + Zero
    + One
    + Sqrt
    + Debug
    + PartialEq
    + PartialOrd
    + Copy
{
    type Real: Zero + Mul<Output = Self::Real> + Div<Output = Self::Real> + Sum + Sqrt + PartialOrd;

    fn abs_sqr(self) -> Self::Real;

    fn abs(self) -> Self::Real;

    fn real_part(self) -> Self::Real;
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
            }
        )+
    };
}

impl_field!(f32, f64); // TODO complex <T: Field> and prime field

// TODO Test mains
// TODO commutative operations (at least Mul)
// TODO Remove dead code (will be used by mains)
// TODO use num_complex::{Complex32 as c32, Complex64 as c64};

#[allow(dead_code)]
fn lerp<V: Mul<f32, Output = V> + Add<Output = V>>(u: V, v: V, t: f32) -> V {
    u * (1. - t) + v * t
}

pub fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32, 4, 4> {
    let fov = (fov.to_radians() / 2.).tan();
    [
        [1. / (ratio * fov), 0., 0., 0.],
        [0., 1. / fov, 0., 0.],
        [
            0.,
            0.,
            (near + far) / (near - far),
            (2. * near * far) / (near - far),
        ],
        [0., 0., -1., 0.],
    ]
    .into()
}

// TODO proection tests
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
    }
}
