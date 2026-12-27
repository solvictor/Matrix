use matrix::matrix::Matrix;

fn main() {
    println!("=== Ex10: Row-Echelon Form ===");

    // Two intersecting lines: unique solution (x = 1, y = 2)
    let intersecting = Matrix::from([[1., 2., 5.], [3., 4., 11.]]);
    let rref = intersecting.row_echelon();
    assert_eq!(rref, Matrix::from([[1., 0., 1.], [0., 1., 2.]]));
    println!("Intersecting lines -> unique point (x=1, y=2):\n{rref}");

    // Two coincident lines: second row becomes zero (line of solutions)
    let coincident = Matrix::from([[1., 2., 3.], [2., 4., 6.]]);
    let rref_line = coincident.row_echelon();
    assert_eq!(rref_line, Matrix::from([[1., 2., 3.], [0., 0., 0.]]));
    println!(
        "Coincident lines -> redundant row vanishes (infinite solutions along a line):\n{rref_line}"
    );
}
