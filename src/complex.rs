use std::{
    fmt::Display,
    iter::Sum,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use crate::{Field, One, Sqrt, Zero};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Complex<T> {
    pub re: T,
    pub im: T,
}

pub type Complex32 = Complex<f32>;
pub type Complex64 = Complex<f64>;

// TODO add two macro c32! and c64! to replace all the ::new of complex numbers
impl<T> Complex<T> {
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    pub fn conj(self) -> Self
    where
        T: Neg<Output = T>,
    {
        Self {
            re: self.re,
            im: -self.im,
        }
    }
}

impl<T: Zero> From<T> for Complex<T> {
    fn from(re: T) -> Self {
        Self { re, im: T::ZERO }
    }
}

impl<T> From<(T, T)> for Complex<T> {
    fn from((re, im): (T, T)) -> Self {
        Self { re, im }
    }
}

impl<T: Display + PartialOrd + Zero + Neg<Output = T> + Copy> Display for Complex<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.im < T::ZERO {
            write!(f, "{} - {}i", self.re, -self.im)
        } else {
            write!(f, "{} + {}i", self.re, self.im)
        }
    }
}

impl<T: Zero> Zero for Complex<T> {
    const ZERO: Self = Self {
        re: T::ZERO,
        im: T::ZERO,
    };
}

impl<T: Zero + One> One for Complex<T> {
    const ONE: Self = Self {
        re: T::ONE,
        im: T::ZERO,
    };
}

impl<T: Add<Output = T>> Add for Complex<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl<T: AddAssign> AddAssign for Complex<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.re += rhs.re;
        self.im += rhs.im;
    }
}

impl<T: Sub<Output = T>> Sub for Complex<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl<T: SubAssign> SubAssign for Complex<T> {
    fn sub_assign(&mut self, rhs: Self) {
        self.re -= rhs.re;
        self.im -= rhs.im;
    }
}

impl<T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T>> Mul for Complex<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

impl<T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T>> MulAssign for Complex<T> {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<T: Copy + Mul<Output = T>> Mul<T> for Complex<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self {
            re: self.re * rhs,
            im: self.im * rhs,
        }
    }
}

impl<T: Neg<Output = T>> Neg for Complex<T> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}

impl<T: Zero + Add<Output = T>> Sum for Complex<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Self::add)
    }
}

macro_rules! impl_complex_float {
    ( $($t:ty),+ ) => {
        $(
            impl Complex<$t> {
                // Use Smith's algorithm to avoid intermediate overflow/underflow in |rhs|^2.
                fn div_impl(self, rhs: Self) -> Self {
                    if Field::abs(rhs.re) >= Field::abs(rhs.im) {
                        let r = rhs.im / rhs.re;
                        let denom = rhs.re + rhs.im * r;
                        Self {
                            re: (self.re + self.im * r) / denom,
                            im: (self.im - self.re * r) / denom,
                        }
                    } else {
                        let r = rhs.re / rhs.im;
                        let denom = rhs.im + rhs.re * r;
                        Self {
                            re: (self.re * r + self.im) / denom,
                            im: (self.im * r - self.re) / denom,
                        }
                    }
                }
            }

            impl Div for Complex<$t> {
                type Output = Self;

                fn div(self, rhs: Self) -> Self::Output {
                    self.div_impl(rhs)
                }
            }

            impl DivAssign for Complex<$t> {
                fn div_assign(&mut self, rhs: Self) {
                    *self = self.div_impl(rhs);
                }
            }

            impl Sqrt for Complex<$t> {
                fn sqrt(self) -> Self {
                    if self.re == 0. && self.im == 0. {
                        return Self::ZERO;
                    }
                    let modulus = self.abs();
                    if self.re >= 0. {
                        let re = Sqrt::sqrt((modulus + self.re) / 2.);
                        Self {
                            re,
                            im: self.im / (2. * re),
                        }
                    } else {
                        let im_abs = Sqrt::sqrt((modulus - self.re) / 2.);
                        Self {
                            re: Field::abs(self.im) / (2. * im_abs),
                            im: if self.im.is_sign_negative() {
                                -im_abs
                            } else {
                                im_abs
                            },
                        }
                    }
                }
            }

            impl Field for Complex<$t> {
                type Real = $t;
                const EPS: Self::Real = <$t as Field>::EPS;

                fn abs_sqr(self) -> Self::Real {
                    self.re * self.re + self.im * self.im
                }

                fn abs(self) -> Self::Real {
                    let a = Field::abs(self.re);
                    let b = Field::abs(self.im);
                    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
                    if hi == 0. {
                        0.
                    } else {
                        let r = lo / hi;
                        hi * Sqrt::sqrt(1. + r * r)
                    }
                }

                fn real_part(self) -> Self::Real {
                    self.re
                }

                fn conj(self) -> Self {
                    Complex::conj(self)
                }
            }
        )+
    };
}

impl_complex_float!(f32, f64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complex_basics_and_display() {
        let a = Complex64::new(3., -2.);
        let b: Complex64 = (3., -2.).into();
        let r = Complex64::from(5.);

        assert_eq!(a, b);
        assert_eq!(r, Complex64::new(5., 0.));
        assert_eq!(a.conj(), Complex64::new(3., 2.));
        assert_eq!(format!("{a}"), "3 - 2i");
        assert_eq!(format!("{}", a.conj()), "3 + 2i");
        assert!(Complex64::ZERO.is_zero());
        assert_eq!(Complex64::ONE, Complex64::new(1., 0.));
    }

    #[test]
    fn test_complex_arithmetic() {
        let mut c = Complex64::new(3., 2.);
        let d = Complex64::new(5., -3.);

        assert_eq!(c + d, Complex64::new(8., -1.));
        assert_eq!(c - d, Complex64::new(-2., 5.));
        assert_eq!(c * d, Complex64::new(21., 1.));
        assert_eq!(c * 2., Complex64::new(6., 4.));
        assert_eq!(-c, Complex64::new(-3., -2.));
        assert_eq!(
            [c, d, Complex64::ONE].into_iter().sum::<Complex64>(),
            Complex64::new(9., -1.)
        );

        c += d;
        assert_eq!(c, Complex64::new(8., -1.));
        c -= d;
        assert_eq!(c, Complex64::new(3., 2.));
        c *= d;
        assert_eq!(c, Complex64::new(21., 1.));
    }

    #[test]
    fn test_complex_division() {
        let one_plus_i = Complex64::new(1., 1.);
        assert_eq!(one_plus_i / one_plus_i, Complex64::ONE);
        assert_eq!(
            Complex64::ONE / Complex64::new(0., 1.),
            Complex64::new(0., -1.)
        );

        let c = Complex64::new(3., 2.);
        let d = Complex64::new(5., -3.);
        let expected = Complex64::new(9. / 34., 19. / 34.);
        assert_approx_eq!(c / d, expected, 1e-12);

        let mut assign = c;
        assign /= d;
        assert_approx_eq!(assign, expected, 1e-12);

        // Large magnitudes that would overflow naive |rhs|^2
        let huge = Complex64::new(1e200, 1e200);
        assert_eq!(huge / huge, Complex64::ONE);

        let c32 = Complex32::new(1., 2.);
        let d32 = Complex32::new(1., -1.);
        assert_approx_eq!(c32 / d32, Complex32::new(-0.5, 1.5), 1e-6);
    }

    #[test]
    fn test_complex_sqrt_and_field() {
        assert_eq!(Complex64::ZERO.sqrt(), Complex64::ZERO);
        assert_eq!(Complex64::new(4., 0.).sqrt(), Complex64::new(2., 0.));
        assert_eq!(Complex64::new(-1., 0.).sqrt(), Complex64::new(0., 1.));
        assert_eq!(Complex64::new(-1., -0.).sqrt(), Complex64::new(0., -1.));
        assert_eq!(Complex64::new(0., 2.).sqrt(), Complex64::new(1., 1.));
        assert_eq!(Complex64::new(0., -2.).sqrt(), Complex64::new(1., -1.));
        assert_eq!(Complex64::new(3., 4.).sqrt(), Complex64::new(2., 1.));
        assert_eq!(Complex64::new(-3., -4.).sqrt(), Complex64::new(1., -2.));

        let near_neg_real = Complex64::new(-4., 1e-12);
        let root = near_neg_real.sqrt();
        assert_approx_eq!(root * root, near_neg_real, 1e-12);

        let z = Complex64::new(3., 4.);
        assert_eq!(z.abs_sqr(), 25.);
        assert_eq!(z.abs(), 5.);
        assert_eq!(z.real_part(), 3.);

        let huge = Complex64::new(3e200, 4e200);
        assert_approx_eq!(huge.abs(), 5e200, 1e186);
    }
}
