use std::array;
use std::fmt::Display;
use std::ops::*;

use crate::vector::Vector;
use crate::{Field, One, Zero};

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Matrix<K: Field, const H: usize, const W: usize> {
    data: [[K; W]; H],
}

impl<K: Field, const N: usize> Matrix<K, N, N> {
    pub fn trace(&self) -> K {
        (0..N).map(|i| self.data[i][i]).sum()
    }

    pub fn determinant(&self) -> K {
        let mut a = self.clone();
        let mut det = K::ONE;

        for col in 0..N {
            let Some(pivot_row) = a.find_pivot(col, col) else {
                return K::ZERO;
            };

            if pivot_row != col {
                a.swap_rows(col, pivot_row);
                det = -det;
            }

            let pivot = a.data[col][col];
            det *= pivot;

            for r in (col + 1)..N {
                let factor = a.data[r][col] / pivot;
                for c in (col + 1)..N {
                    let val = a.data[col][c];
                    a.data[r][c] -= factor * val;
                }
            }
        }

        det
    }

    pub fn inverse(&self) -> Result<Self, &str> {
        let mut a = self.clone();
        let mut inv = Matrix::<K, N, N>::ONE;

        for col in 0..N {
            let pivot_row = a
                .find_pivot(col, col)
                .ok_or("Singular matrix has no inverse")?;

            a.swap_rows(col, pivot_row);
            inv.swap_rows(col, pivot_row);

            let divisor = a.data[col][col];
            a.scale_row(col, divisor);
            a.data[col][col] = K::ONE;
            inv.scale_row(col, divisor);

            for r in 0..N {
                if r != col {
                    let factor = a.data[r][col];
                    if !factor.is_zero() {
                        a.sub_scaled_row(r, col, factor);
                        inv.sub_scaled_row(r, col, factor);
                    }
                    a.data[r][col] = K::ZERO;
                }
            }
        }

        Ok(inv)
    }
}

impl<K: Field, const H: usize, const W: usize> Matrix<K, H, W> {
    pub fn transpose(&self) -> Matrix<K, W, H> {
        array::from_fn(|i| array::from_fn(|j| self.data[j][i].conj())).into()
    }

    #[inline(always)]
    fn find_pivot(&self, row: usize, col: usize) -> Option<usize> {
        (row..H)
            .map(|r| (r, self.data[r][col].abs()))
            .filter(|&(_, mag)| mag > K::EPS)
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(r, _)| r)
    }

    #[inline(always)]
    fn swap_rows(&mut self, a: usize, b: usize) {
        if a != b {
            self.data.swap(a, b);
        }
    }

    #[inline(always)]
    fn scale_row(&mut self, r: usize, d: K) {
        self.data[r].iter_mut().for_each(|x| *x /= d);
    }

    #[inline(always)]
    fn sub_scaled_row(&mut self, target: usize, src: usize, factor: K) {
        let src_row = self.data[src];
        for (t, s) in self.data[target].iter_mut().zip(src_row) {
            *t -= factor * s;
        }
    }

    pub fn row_echelon(&self) -> Self {
        let mut echeloned = self.clone();
        let mut pivot_col = 0;

        for row in 0..H {
            let pivot_row = loop {
                if pivot_col >= W {
                    return echeloned;
                }
                match echeloned.find_pivot(row, pivot_col) {
                    Some(p) => break p,
                    None => {
                        for r in &mut echeloned.data[row..] {
                            r[pivot_col] = K::ZERO;
                        }
                        pivot_col += 1;
                    }
                }
            };

            echeloned.swap_rows(row, pivot_row);

            let divisor = echeloned.data[row][pivot_col];
            echeloned.scale_row(row, divisor);
            echeloned.data[row][pivot_col] = K::ONE;

            for j in 0..H {
                if j != row {
                    let hold = echeloned.data[j][pivot_col];
                    if !hold.is_zero() {
                        echeloned.sub_scaled_row(j, row, hold);
                    }
                    echeloned.data[j][pivot_col] = K::ZERO;
                }
            }

            pivot_col += 1;
        }

        echeloned
    }

    pub fn rank(&self) -> usize {
        self.row_echelon()
            .data
            .iter()
            .enumerate()
            .find_map(|(i, row)| row.iter().all(K::is_zero).then_some(i))
            .unwrap_or(H)
    }
}

impl<K: Field, const H: usize, const W: usize> Zero for Matrix<K, H, W> {
    const ZERO: Self = Self {
        data: [[K::ZERO; W]; H],
    };
}

impl<K: Field, const N: usize> One for Matrix<K, N, N> {
    const ONE: Self = {
        let mut data = [[K::ZERO; N]; N];
        let mut i = 0;
        while i < N {
            data[i][i] = K::ONE;
            i += 1;
        }
        Self { data }
    };
}

impl<K: Field, const H: usize, const W: usize> Add for Matrix<K, H, W> {
    type Output = Matrix<K, H, W>;

    fn add(self, rhs: Self) -> Self::Output {
        array::from_fn(|i| array::from_fn(|j| self.data[i][j] + rhs.data[i][j])).into()
    }
}

impl<K: Field, const H: usize, const W: usize> Sub for Matrix<K, H, W> {
    type Output = Matrix<K, H, W>;

    fn sub(self, rhs: Self) -> Self::Output {
        array::from_fn(|i| array::from_fn(|j| self.data[i][j] - rhs.data[i][j])).into()
    }
}

impl<K, S, const H: usize, const W: usize> Mul<S> for Matrix<K, H, W>
where
    K: Field + Mul<S, Output = K>,
    S: Copy,
{
    type Output = Matrix<K, H, W>;

    fn mul(self, rhs: S) -> Self::Output {
        array::from_fn(|i| array::from_fn(|j| self.data[i][j] * rhs)).into()
    }
}

impl<K: Field, const H: usize, const W: usize> Mul<Vector<K, W>> for Matrix<K, H, W> {
    type Output = Vector<K, H>;

    fn mul(self, rhs: Vector<K, W>) -> Self::Output {
        array::from_fn(|i| (0..W).map(|j| self.data[i][j] * rhs.data[j]).sum()).into()
    }
}

impl<K: Field, const H: usize, const N: usize, const W: usize> Mul<Matrix<K, N, W>>
    for Matrix<K, H, N>
{
    type Output = Matrix<K, H, W>;

    fn mul(self, rhs: Matrix<K, N, W>) -> Self::Output {
        array::from_fn(|i| {
            array::from_fn(|j| (0..N).map(|k| self.data[i][k] * rhs.data[k][j]).sum())
        })
        .into()
    }
}

impl<K: Field, const H: usize, const W: usize> Index<(usize, usize)> for Matrix<K, H, W> {
    type Output = K;

    fn index(&self, (y, x): (usize, usize)) -> &Self::Output {
        &self.data[y][x]
    }
}

impl<K: Field, const H: usize, const W: usize> From<[[K; W]; H]> for Matrix<K, H, W> {
    fn from(value: [[K; W]; H]) -> Self {
        Self { data: value }
    }
}

impl<K: Field, const H: usize, const W: usize> Display for Matrix<K, H, W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Matrix {\n")?;

        for row in self.data {
            f.write_fmt(format_args!("   {:?}\n", row))?;
        }
        f.write_str("}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn test_matrix() {
        let mat1 = Matrix::from([[1., 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
        let mat2 = Matrix::from([[9., 8., 7.], [6., 5., 4.], [3., 2., 1.]]);

        assert_eq!(
            mat1.clone() + mat2.clone(),
            [[10., 10., 10.], [10., 10., 10.], [10., 10., 10.]].into()
        );
        assert_eq!(
            mat1.clone() - mat2.clone(),
            [[-8., -6., -4.], [-2., 0., 2.], [4., 6., 8.]].into()
        );
        assert_eq!(
            mat1 * 5.,
            [[5., 10., 15.], [20., 25., 30.], [35., 40., 45.]].into()
        );

        let a = Matrix::from([[2.]]);
        let b = Matrix::from([[3.]]);
        assert_eq!(a.clone() + b.clone(), [[5.]].into());
        assert_eq!(a.clone() - b, [[-1.]].into());
        assert_eq!(a * 4., [[8.]].into());
    }

    #[test]
    fn test_matrix_mul_vector() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        let v = Vector::from([4., 2.]);
        assert_eq!(u * v, [4., 2.].into());

        let u = Matrix::from([[2., 0.], [0., 2.]]);
        let v = Vector::from([4., 2.]);
        assert_eq!(u * v, [8., 4.].into());

        let u = Matrix::from([[2., -2.], [-2., 2.]]);
        let v = Vector::from([4., 2.]);
        assert_eq!(u * v, [4., -4.].into());

        let u = Matrix::from([[1., 2.], [3., 4.], [5., 6.]]);
        let v = Vector::from([7., 8.]);
        assert_eq!(u * v, [23., 53., 83.].into());

        let u = Matrix::from([[3.]]);
        let v = Vector::from([4.]);
        assert_eq!(u * v, [12.].into());
    }

    #[test]
    fn test_matrix_mul_matrix() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        let v = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u * v, [[1., 0.], [0., 1.]].into());

        let u = Matrix::from([[1., 0.], [0., 1.]]);
        let v = Matrix::from([[2., 1.], [4., 2.]]);
        assert_eq!(u * v, [[2., 1.], [4., 2.]].into());

        let u = Matrix::from([[3., -5.], [6., 8.]]);
        let v = Matrix::from([[2., 1.], [4., 2.]]);
        assert_eq!(u * v, [[-14., -7.], [44., 22.]].into());

        let u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        let v = Matrix::from([[10., 11.], [20., 21.], [30., 31.]]);
        assert_eq!(u * v, [[140., 146.], [320., 335.]].into());

        let u = Matrix::from([[3.]]);
        let v = Matrix::from([[4.]]);
        assert_eq!(u * v, [[12.]].into());
    }

    #[test]
    fn test_matrix_trace() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u.trace(), 2.);

        let u = Matrix::from([[2., -5., 0.], [4., 3., 7.], [-2., 3., 4.]]);
        assert_eq!(u.trace(), 9.);

        let u = Matrix::from([[-2., -8., 4.], [1., -23., 4.], [0., 6., 4.]]);
        assert_eq!(u.trace(), -21.);

        let u = Matrix::from([[5.]]);
        assert_eq!(u.trace(), 5.);
    }

    #[test]
    fn test_matrix_transpose() {
        let u = Matrix::from([[1., 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
        assert_eq!(
            u.transpose(),
            [[1., 4., 7.], [2., 5., 8.], [3., 6., 9.]].into()
        );
        assert_eq!(u.transpose().transpose(), u);

        let u = Matrix::from([[1., 2.], [3., 4.], [5., 6.]]);
        assert_eq!(u.transpose(), [[1., 3., 5.], [2., 4., 6.]].into());
        assert_eq!(u.transpose().transpose(), u);

        let u = Matrix::from([[5.]]);
        assert_eq!(u.transpose(), [[5.]].into());
    }

    #[test]
    fn test_matrix_row_echelon() {
        let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_eq!(
            u.row_echelon(),
            [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].into()
        );

        let u = Matrix::from([[1., 2.], [3., 4.]]);
        assert_eq!(u.row_echelon(), [[1., 0.], [0., 1.]].into());

        let u = Matrix::from([[1., 2.], [2., 4.]]);
        assert_eq!(u.row_echelon(), [[1., 2.], [0., 0.]].into());

        let u = Matrix::from([
            [8., 5., -2., 4., 28.],
            [4., 2.5, 20., 4., -4.],
            [8., 5., 1., 4., 17.],
        ]);
        let actual = u.row_echelon();
        let expected: Matrix<f64, 3, 5> = [
            [1., 0.625, 0., 0., -73. / 6.],
            [0., 0., 1., 0., -11. / 3.],
            [0., 0., 0., 1., 29.5],
        ]
        .into();
        for r in 0..3 {
            for c in 0..5 {
                assert_approx_eq!(actual[(r, c)], expected[(r, c)], 1e-12);
            }
        }

        let u = Matrix::from([[2., 1., -1., 8.], [-3., -1., 2., -11.], [-2., 1., 2., -3.]]);
        let actual = u.row_echelon();
        let expected: Matrix<f64, 3, 4> =
            [[1., 0., 0., 2.], [0., 1., 0., 3.], [0., 0., 1., -1.]].into();
        for r in 0..3 {
            for c in 0..4 {
                assert_approx_eq!(actual[(r, c)], expected[(r, c)], 1e-12);
            }
        }

        let u = Matrix::from([[5.]]);
        assert_eq!(u.row_echelon(), [[1.]].into());

        let u = Matrix::from([[0.]]);
        assert_eq!(u.row_echelon(), [[0.]].into());
    }

    #[test]
    fn test_matrix_determinant() {
        let u = Matrix::from([[1., -1.], [-1., 1.]]);
        assert_eq!(u.determinant(), 0.);

        let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
        assert_eq!(u.determinant(), 8.);

        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
        assert_eq!(u.determinant(), -174.);

        let u = Matrix::from([
            [8., 5., -2., 4.],
            [4., 2.5, 20., 4.],
            [8., 5., 1., 4.],
            [28., -4., 17., 1.],
        ]);
        assert_eq!(u.determinant(), 1032.);

        let u = Matrix::from([
            [2., -1., 3., 0., -2., 1.],
            [4., -1., 5., 2., -3., 4.],
            [-2., 3., -4., 1., 4., -1.],
            [6., -2., 8., 3., -5., 7.],
            [-4., 4., -6., 2., 7., -2.],
            [2., 1., 2., 4., -1., 8.],
        ]);
        assert_approx_eq!(u.determinant(), -6., 1e-12);

        let u = Matrix::from([[5.]]);
        assert_eq!(u.determinant(), 5.);

        let u = Matrix::from([[0.]]);
        assert_eq!(u.determinant(), 0.);
    }

    #[test]
    fn test_matrix_inverse() {
        let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_eq!(
            u.inverse(),
            Ok([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].into())
        );

        let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
        assert_eq!(
            u.inverse(),
            Ok([[0.5, 0., 0.], [0., 0.5, 0.], [0., 0., 0.5]].into())
        );

        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
        assert_eq!(
            u.inverse(),
            Ok([
                [0.6494252873563219, 0.09770114942528735, -0.6551724137931034],
                [
                    -0.7816091954022988,
                    -0.12643678160919541,
                    0.9655172413793103,
                ],
                [
                    0.14367816091954022,
                    0.07471264367816091,
                    -0.2068965517241379,
                ],
            ]
            .into())
        );

        let u = Matrix::from([[2., 3.], [4., 6.]]);
        assert_matches!(u.inverse(), Err(_));

        let u = Matrix::from([[5.]]);
        assert_eq!(u.inverse(), Ok([[0.2]].into()));

        let u = Matrix::from([[0.]]);
        assert_matches!(u.inverse(), Err(_));
    }

    #[test]
    fn test_matrix_rank() {
        let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_eq!(u.rank(), 3);

        let u = Matrix::from([[1., 2., 0., 0.], [2., 4., 0., 0.], [-1., 2., 1., 1.]]);
        assert_eq!(u.rank(), 2);

        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.], [21., 18., 7.]]);
        assert_eq!(u.rank(), 3);

        let u = Matrix::from([[5.]]);
        assert_eq!(u.rank(), 1);

        let u = Matrix::from([[0.]]);
        assert_eq!(u.rank(), 0);
    }

    #[test]
    fn test_complex_matrix() {
        use crate::{Complex32, Complex64};

        let i = Complex64::new(0., 1.);
        let a = Matrix::from([
            [Complex64::ONE, i],
            [Complex64::ZERO, Complex64::new(2., 0.)],
        ]);
        let b = Matrix::from([
            [Complex64::new(1., 1.), Complex64::ZERO],
            [i, Complex64::ONE],
        ]);

        assert_eq!(a.trace(), Complex64::new(3., 0.));
        assert_eq!(
            a.transpose(),
            [
                [Complex64::ONE, Complex64::ZERO],
                [-i, Complex64::new(2., 0.)]
            ]
            .into()
        );
        assert_eq!(a.determinant(), Complex64::new(2., 0.));
        assert_eq!(a.rank(), 2);

        let inv_a = a.inverse().unwrap();
        assert_eq!(a.clone() * inv_a, Matrix::<Complex64, 2, 2>::ONE);

        let inv_b = b.inverse().unwrap();
        let prod = b * inv_b;
        for r in 0..2 {
            for c in 0..2 {
                let expected = if r == c {
                    Complex64::ONE
                } else {
                    Complex64::ZERO
                };
                assert_approx_eq!(prod[(r, c)], expected, 1e-12);
            }
        }

        let s = Matrix::from([
            [Complex32::new(1., 1.), Complex32::new(2., 2.)],
            [Complex32::new(2., 2.), Complex32::new(4., 4.)],
        ]);
        assert_eq!(s.rank(), 1);
        assert!(s.inverse().is_err());
        assert_eq!(s.determinant(), Complex32::ZERO);
    }

    #[test]
    fn test_numerical_stability() {
        use crate::Complex32;

        // Exact integer singular f32 matrix: row2 = 2*row0 + 3*row1
        let m1 = Matrix::from([[3_f32, 7., 11.], [13., 17., 19.], [45., 65., 79.]]);
        assert_eq!(m1.rank(), 2);
        assert!(m1.inverse().is_err());
        assert_eq!(m1.determinant(), 0.);

        // Non-dyadic float singular f32 matrix: row2 = row0 + row1
        let m2 = Matrix::from([[0.3_f32, 0.7, 1.1], [0.2, 0.5, 0.9], [0.5, 1.2, 2.]]);
        assert_eq!(m2.rank(), 2);
        assert!(m2.inverse().is_err());
        assert_eq!(m2.determinant(), 0.);

        // Complex singular matrix with non-exact floating-point rounding
        let c1 = Complex32::new(3., 1.);
        let c2 = Complex32::new(7., -2.);
        let k = Complex32::new(0.3, 0.7);
        let mc = Matrix::from([[c1, c2], [c1 * k, c2 * k]]);
        assert_eq!(mc.rank(), 1);
        assert!(mc.inverse().is_err());
        assert_eq!(mc.determinant(), Complex32::ZERO);
    }
}
