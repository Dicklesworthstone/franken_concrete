//! The canonical, read-only M0 front door.

mod app;

use std::io::{self, Write};

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (body, exit) = app::run(&args);
    match writeln!(io::stdout().lock(), "{body}") {
        Ok(()) => std::process::ExitCode::from(exit),
        Err(error) => {
            eprintln!("fconc: could not write response: {error}");
            std::process::ExitCode::from(5)
        }
    }
}
