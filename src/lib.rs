mod complex;
mod matrix;
mod vector;

use crate::matrix::Matrix;
use std::{fmt::Debug, iter::Sum, ops::*};

pub trait Abs {
    fn abs_sqr(self) -> f64;

    fn abs(self) -> f64;
}

pub trait Sqrt {
    fn sqrt(self) -> Self;
}

pub trait Zero: PartialEq + Sized {
    const ZERO: Self;

    fn is_zero(&self) -> bool {
        *self == Self::ZERO
    }
}

pub trait One {
    const ONE: Self;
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
    + Abs
    + Sqrt
    + Zero
    + One
    + Debug
    + PartialEq
    + PartialOrd
    + Copy
{
}

// Implement it on any type that already can
impl<
    T: Add<Output = T>
        + AddAssign
        + Sub<Output = T>
        + SubAssign
        + Mul<Output = T>
        + MulAssign
        + Div<Output = T>
        + DivAssign
        + Neg<Output = T>
        + Sum<T>
        + Abs
        + Sqrt
        + Zero
        + One
        + Debug
        + PartialEq
        + PartialOrd
        + Copy,
> Field for T
{
}

macro_rules! impl_traits {
    ( $($t:ty),+ ) => {
        $(
            impl Abs for $t {
                fn abs_sqr(self) -> f64 {
                    (self * self) as f64
                }

                fn abs(self) -> f64 {
                    <$t>::abs(self) as f64
                }
            }

            impl Sqrt for $t {
                fn sqrt(self) -> Self {
                    <$t>::sqrt(self)
                }
            }

            impl Zero for $t {
                const ZERO: Self = 0.;
            }

            impl One for $t {
                const ONE: Self = 1.;
            }
        )+
    };
}

impl_traits!(f32, f64); // TODO complex <T: Field> and prime field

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
