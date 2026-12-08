use std::{
    iter::Sum,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use crate::{Field, One, Sqrt, Zero};

// TODO Test for complex + for each exercices + f32
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
struct Complex64 {
    re: f64,
    im: f64,
}

impl Zero for Complex64 {
    const ZERO: Self = Self { re: 0.0, im: 0.0 };
}

impl One for Complex64 {
    const ONE: Self = Self { re: 1.0, im: 0.0 };
}

impl Sqrt for Complex64 {
    fn sqrt(self) -> Self {
        let modulus = self.abs();
        Complex64 {
            re: ((modulus + self.re) / 2.).sqrt(),
            im: self.im.signum() * ((modulus - self.re) / 2.).sqrt(),
        }
    }
}

impl Field for Complex64 {
    type Real = f64;

    fn abs_sqr(self) -> Self::Real {
        self.re * self.re + self.im * self.im
    }

    fn abs(self) -> Self::Real {
        self.re.hypot(self.im)
    }

    fn real_part(self) -> Self::Real {
        self.re
    }
}

impl Add for Complex64 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl AddAssign for Complex64 {
    fn add_assign(&mut self, rhs: Self) {
        self.re += rhs.re;
        self.im += rhs.im;
    }
}

impl Sub for Complex64 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl SubAssign for Complex64 {
    fn sub_assign(&mut self, rhs: Self) {
        self.re -= rhs.re;
        self.im -= rhs.im;
    }
}

impl Mul for Complex64 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

impl MulAssign for Complex64 {
    fn mul_assign(&mut self, rhs: Self) {
        let re = self.re;
        self.re = re * rhs.re - self.im * rhs.im;
        self.im = re * rhs.im + self.im * rhs.re;
    }
}

impl Div for Complex64 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        let dv = rhs.re.powi(2) + rhs.im.powi(2);
        Self {
            re: (self.re * rhs.re + self.im * rhs.im) / dv,
            im: (self.im * rhs.re + self.re * rhs.im) / dv,
        }
    }
}

impl DivAssign for Complex64 {
    fn div_assign(&mut self, rhs: Self) {
        let dv = rhs.re.powi(2) + rhs.im.powi(2);
        let re = self.re;
        self.re = (re * rhs.re + self.im * rhs.im) / dv;
        self.im = (self.im * rhs.re + re * rhs.im) / dv;
    }
}

impl Neg for Complex64 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}

impl Sum for Complex64 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Self::add)
    }
}
