use matrix::projection;
use std::{error::Error, fs, io, path::Path, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    println!("=== Ex14: Projection Matrix ===");

    let proj = projection(70., 1., 1., 1000.);

    let lines = format!(
        "{}, {}, {}, {}\n{}, {}, {}, {}\n{}, {}, {}, {}\n{}, {}, {}, {}",
        proj[(0, 0)],
        proj[(1, 0)],
        proj[(2, 0)],
        proj[(3, 0)],
        proj[(0, 1)],
        proj[(1, 1)],
        proj[(2, 1)],
        proj[(3, 1)],
        proj[(0, 2)],
        proj[(1, 2)],
        proj[(2, 2)],
        proj[(3, 2)],
        proj[(0, 3)],
        proj[(1, 3)],
        proj[(2, 3)],
        proj[(3, 3)],
    );

    println!("{lines}");

    let display_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("matrix_display");
    let display_executable = display_dir.join("display");
    if !display_executable.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "matrix_display/display was not found. Please download the matrix_display directory from the project repository and place it next to the project.",
        )
        .into());
    }

    fs::write(display_dir.join("proj"), lines)?;

    let status = Command::new("env")
        .args(["-u", "WAYLAND_DISPLAY", "./display"])
        .current_dir(display_dir)
        .status()?;

    status
        .success()
        .ok_or(format!("matrix_display/display exited with status {status}").into())
}
