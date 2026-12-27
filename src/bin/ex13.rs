use matrix::matrix::Matrix;

fn main() {
    println!("=== Ex13: Rank ===");

    // Full rank: 3D image
    let full_3d = Matrix::from([[2., 0., 0.], [0., 3., 0.], [0., 0., 4.]]);
    assert_eq!(full_3d.rank(), 3);
    println!(
        "3D scaling -> image is 3D space:      rank = {}",
        full_3d.rank()
    );

    // Projection onto xy-plane: 2D image
    let to_plane = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 0.]]);
    assert_eq!(to_plane.rank(), 2);
    println!(
        "Projection to xy-plane -> 2D image:   rank = {}",
        to_plane.rank()
    );

    // Collinear columns: 1D line image
    let to_line = Matrix::from([[1., 2., -1.], [2., 4., -2.], [3., 6., -3.]]);
    assert_eq!(to_line.rank(), 1);
    println!(
        "Collinear columns -> 1D line image:   rank = {}",
        to_line.rank()
    );

    // Zero matrix: 0D point image
    let to_origin = Matrix::from([[0., 0., 0.], [0., 0., 0.], [0., 0., 0.]]);
    assert_eq!(to_origin.rank(), 0);
    println!(
        "Zero matrix -> 0D point (origin):     rank = {}",
        to_origin.rank()
    );

    // Non-square R^3 -> R^2 map: 2D image
    let r3_to_r2 = Matrix::from([[1., 0., 2.], [0., 1., 3.]]);
    assert_eq!(r3_to_r2.rank(), 2);
    println!(
        "Map R^3 -> R^2 -> 2D image (1D kernel): rank = {}",
        r3_to_r2.rank()
    );
}
