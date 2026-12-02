use matrix::projection;
use std::{
    fs::{self},
    path::{Path, PathBuf},
};

fn main() -> Result<(), std::io::Error> {
    let proj = projection(70., 1., 1., 1000.);
    let lines = format!(
        "{}, {}, {}, {}\n{}, {}, {}, {}\n{}, {}, {}, {}\n{}, {}, {}, {}",
        proj[(0, 0)],
        proj[(0, 1)],
        proj[(0, 2)],
        proj[(0, 3)],
        proj[(1, 0)],
        proj[(1, 1)],
        proj[(1, 2)],
        proj[(1, 3)],
        proj[(2, 0)],
        proj[(2, 1)],
        proj[(2, 2)],
        proj[(2, 3)],
        proj[(3, 0)],
        proj[(3, 1)],
        proj[(3, 2)],
        proj[(3, 3)],
    );
    println!("{lines}");
    let mut proj_path = PathBuf::from("./proj");
    let display_path = Path::new("./matrix_display");
    if display_path.exists() {
        proj_path = display_path.join(proj_path);
    }
    fs::write(proj_path, lines)
}
