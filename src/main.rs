use std::{path::PathBuf, process::ExitCode};

use pxp::runtime::{
    execute_source,
    phpt::{PhptStatus, execute_phpt_files},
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
    if phpt {
        let mut paths = vec![PathBuf::from(path)];
        paths.extend(arguments.map(PathBuf::from));
        let paths = match expand_phpt_paths(paths) {
            Ok(paths) => paths,
            Err(error) => {
                eprintln!("PHPT ERROR: {error}");
                return ExitCode::FAILURE;
            }
        };
        return print_phpt_report(&paths);
    }

    if arguments.next().is_some() {
        eprintln!(
            "usage: pxp <source-file> | pxp --phpt <file> [file ...] | pxp --phpt <directory>"
        );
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

fn expand_phpt_paths(inputs: Vec<PathBuf>) -> std::io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for input in inputs {
        if input.is_dir() {
            for entry in std::fs::read_dir(input)? {
                let path = entry?.path();
                if path
                    .extension()
                    .is_some_and(|extension| extension == "phpt")
                {
                    paths.push(path);
                }
            }
        } else {
            paths.push(input);
        }
    }
    paths.sort();
    Ok(paths)
}

fn print_phpt_report(paths: &[PathBuf]) -> ExitCode {
    let report = execute_phpt_files(paths);
    for file in &report.files {
        let label = match &file.result {
            Ok(result) => match &result.status {
                PhptStatus::Pass => format!("PASS {}", file.path.display()),
                PhptStatus::Skip(reason) => format!("SKIP {}: {reason}", file.path.display()),
                PhptStatus::Unsupported(reason) => {
                    format!("UNSUPPORTED {}: {reason}", file.path.display())
                }
                PhptStatus::Fail { expected, actual } => format!(
                    "FAIL {}: expected {expected:?}, got {actual:?}",
                    file.path.display()
                ),
            },
            Err(error) => format!("ERROR {}: {error}", file.path.display()),
        };
        let dots = ".".repeat(4.max(56usize.saturating_sub(label.len())));
        println!("{label} {dots} {}", format_duration(file.elapsed));
    }

    let pass = report.count(|status| matches!(status, PhptStatus::Pass));
    let skip = report.count(|status| matches!(status, PhptStatus::Skip(_)));
    let unsupported = report.count(|status| matches!(status, PhptStatus::Unsupported(_)));
    let fail = report.count(|status| matches!(status, PhptStatus::Fail { .. }));
    let errors = report.error_count();
    println!();
    println!(
        "PHPT: {} tests . . . . PASS {pass}  SKIP {skip}  UNSUPPORTED {unsupported}  FAIL {fail}  ERROR {errors} . . . . {}",
        report.files.len(),
        format_duration(report.elapsed)
    );
    if fail > 0 || errors > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn format_duration(duration: std::time::Duration) -> String {
    if duration.as_secs_f64() < 1.0 {
        format!("{:.2}ms", duration.as_secs_f64() * 1_000.0)
    } else {
        format!("{:.2}s", duration.as_secs_f64())
    }
}
