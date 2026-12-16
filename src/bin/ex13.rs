use matrix::matrix::Matrix;

fn main() {
    let a = Matrix::from([
        [1.0_f32, 2.0, 0.0, 0.0],
        [2.0, 4.0, 0.0, 0.0],
        [-1.0, 2.0, 1.0, 1.0],
    ]);
    let result = a.rank();
    assert_eq!(result, 2);
    println!("Rank: {result}");
}
