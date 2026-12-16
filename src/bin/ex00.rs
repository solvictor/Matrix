use matrix::{matrix::Matrix, vector::Vector};

fn main() {
    let u = Vector::from([2.0_f32, 3.0]);
    let v = Vector::from([5.0_f32, 7.0]);
    assert_eq!(u.clone() + v.clone(), Vector::from([7.0, 10.0]));
    assert_eq!(u.clone() - v.clone(), Vector::from([-3.0, -4.0]));
    assert_eq!(u.clone() * 2.0, Vector::from([4.0, 6.0]));
    println!("Vector add: {}", u.clone() + v.clone());
    println!("Vector subtract: {}", u.clone() - v.clone());
    println!("Vector scale: {}", u * 2.0);

    let a = Matrix::from([[1.0_f32, 2.0], [3.0, 4.0]]);
    let b = Matrix::from([[4.0_f32, 3.0], [2.0, 1.0]]);
    assert_eq!(
        a.clone() + b.clone(),
        Matrix::from([[5.0, 5.0], [5.0, 5.0]])
    );
    assert_eq!(
        a.clone() - b.clone(),
        Matrix::from([[-3.0, -1.0], [1.0, 3.0]])
    );
    assert_eq!(a.clone() * 2.0, Matrix::from([[2.0, 4.0], [6.0, 8.0]]));
    println!("Matrix add:\n{}", a.clone() + b.clone());
    println!("Matrix subtract:\n{}", a.clone() - b.clone());
    println!("Matrix scale:\n{}", a * 2.0);
}
