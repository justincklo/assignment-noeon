use std::io::{self, Read, Write};
use std::process::ExitCode;

use mirrors_and_lasers::{solve, Input};

fn main() -> ExitCode {
    let mut buf = String::new();
    if let Err(e) = io::stdin().lock().read_to_string(&mut buf) {
        eprintln!("error reading stdin: {e}");
        return ExitCode::from(2);
    }

    let input = match Input::parse(&buf) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("parse error: {e}");
            return ExitCode::from(1);
        }
    };

    let result = solve(&input);
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let _ = writeln!(out, "{result}");
    ExitCode::SUCCESS
}
