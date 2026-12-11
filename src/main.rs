use std::process::ExitCode;

use pxp::runtime::execute_source;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    let Some(path) = arguments.next() else {
        eprintln!("usage: pxp <source-file>");
        return ExitCode::FAILURE;
    };
    if arguments.next().is_some() {
        eprintln!("usage: pxp <source-file>");
        return ExitCode::FAILURE;
    }

    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {}: {error}", path.to_string_lossy());
            return ExitCode::FAILURE;
        }
    };

    match execute_source(&source) {
        Ok(value) => {
            if let Some(integer) = value.as_int() {
                println!("{integer}");
                ExitCode::SUCCESS
            } else {
                eprintln!("execution returned a non-integer value");
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
