use std::process::ExitCode;

use pxp::runtime::{
    execute_source,
    phpt::{PhptStatus, execute_phpt},
};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    let Some(first) = arguments.next() else {
        eprintln!("usage: pxp <source-file> | pxp --phpt <file>");
        return ExitCode::FAILURE;
    };
    let (phpt, path) = if first == "--phpt" {
        let Some(path) = arguments.next() else {
            eprintln!("usage: pxp <source-file> | pxp --phpt <file>");
            return ExitCode::FAILURE;
        };
        (true, path)
    } else {
        (false, first)
    };
    if arguments.next().is_some() {
        eprintln!("usage: pxp <source-file> | pxp --phpt <file>");
        return ExitCode::FAILURE;
    }

    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {}: {error}", path.to_string_lossy());
            return ExitCode::FAILURE;
        }
    };

    if phpt {
        return match execute_phpt(&source) {
            Ok(result) => {
                match result.status {
                    PhptStatus::Pass => println!("PASS {}", result.name.trim()),
                    PhptStatus::Skip(reason) => println!("SKIP {}: {reason}", result.name.trim()),
                    PhptStatus::Unsupported(reason) => {
                        println!("UNSUPPORTED {}: {reason}", result.name.trim())
                    }
                    PhptStatus::Fail { expected, actual } => {
                        eprintln!(
                            "FAIL {}: expected {expected:?}, got {actual:?}",
                            result.name.trim()
                        );
                        return ExitCode::FAILURE;
                    }
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("PHPT ERROR: {error}");
                ExitCode::FAILURE
            }
        };
    }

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
