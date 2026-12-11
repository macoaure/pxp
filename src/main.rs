use std::{
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    time::{Duration, Instant},
};

use pxp::runtime::{execute_source, phpt::PhptStatus};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    let Some(first) = arguments.next() else {
        eprintln!(
            "usage: pxp <source-file> | pxp --phpt <file> [file ...] | pxp --phpt <directory>"
        );
        return ExitCode::FAILURE;
    };
    let (phpt, path) = if first == "--phpt" {
        let Some(path) = arguments.next() else {
            eprintln!(
                "usage: pxp <source-file> | pxp --phpt <file> [file ...] | pxp --phpt <directory>"
            );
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
    let started = Instant::now();
    let width = terminal_width();
    let color = io::stdout().is_terminal();
    let mut summary = Summary::default();

    for path in paths {
        let file = pxp::runtime::execute_phpt_file(path);
        summary.record(
            file.result.as_ref().ok().map(|result| &result.status),
            file.result.is_err(),
        );
        print_phpt_line(&file.path, file.result.as_ref(), file.elapsed, width, color);
        let _ = io::stdout().flush();
    }

    println!();
    println!(
        "{}PHPT: {} tests . . . . PASS {}  SKIP {}  UNSUPPORTED {}  FAIL {}  ERROR {} . . . . {}{}",
        color_code(color, "1;36"),
        paths.len(),
        summary.pass,
        summary.skip,
        summary.unsupported,
        summary.fail,
        summary.errors,
        format_duration(started.elapsed()),
        color_code(color, "0"),
    );
    if summary.fail > 0 || summary.errors > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[derive(Default)]
struct Summary {
    pass: usize,
    skip: usize,
    unsupported: usize,
    fail: usize,
    errors: usize,
}

impl Summary {
    fn record(&mut self, status: Option<&PhptStatus>, error: bool) {
        if error {
            self.errors += 1;
            return;
        }
        match status {
            Some(PhptStatus::Pass) => self.pass += 1,
            Some(PhptStatus::Skip(_)) => self.skip += 1,
            Some(PhptStatus::Unsupported(_)) => self.unsupported += 1,
            Some(PhptStatus::Fail { .. }) => self.fail += 1,
            None => self.errors += 1,
        }
    }
}

fn print_phpt_line(
    path: &Path,
    result: Result<&pxp::runtime::PhptResult, &pxp::runtime::PhptError>,
    elapsed: Duration,
    width: usize,
    color: bool,
) {
    let (status, detail, code) = match result {
        Ok(result) => match &result.status {
            PhptStatus::Pass => ("PASS", String::new(), "32"),
            PhptStatus::Skip(reason) => ("SKIP", reason.clone(), "33"),
            PhptStatus::Unsupported(reason) => ("UNSUPPORTED", reason.clone(), "36"),
            PhptStatus::Fail { expected, actual } => (
                "FAIL",
                format!("expected {expected:?}, got {actual:?}"),
                "31",
            ),
        },
        Err(error) => ("ERROR", error.to_string(), "31"),
    };
    let name = fit_text(
        &path.display().to_string(),
        width.saturating_sub(status.len() + 14),
    );
    let visible = status.len() + 1 + name.chars().count();
    let dots = ".".repeat(4.max(width.saturating_sub(visible + 9)));
    println!(
        "{}{status}{} {name} {dots} {}{}",
        color_code(color, code),
        color_code(color, "0"),
        format_duration(elapsed),
        if detail.is_empty() {
            String::new()
        } else {
            format!(" — {detail}")
        },
    );
}

fn fit_text(value: &str, limit: usize) -> String {
    let limit = limit.max(8);
    let length = value.chars().count();
    if length <= limit {
        return value.to_owned();
    }
    let tail: String = value.chars().rev().take(limit - 3).collect();
    format!("...{}", tail.chars().rev().collect::<String>())
}

fn terminal_width() -> usize {
    if let Ok(columns) = std::env::var("COLUMNS")
        && let Ok(columns) = columns.parse::<usize>()
        && columns > 0
    {
        return columns;
    }
    if let Ok(output) = Command::new("stty")
        .arg("size")
        .stdin(Stdio::inherit())
        .output()
        && output.status.success()
        && let Some(columns) = String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .nth(1)
            .and_then(|value| value.parse::<usize>().ok())
    {
        return columns;
    }
    80
}

fn color_code(enabled: bool, code: &str) -> &'static str {
    if enabled {
        match code {
            "1;36" => "\x1b[1;36m",
            "32" => "\x1b[32m",
            "33" => "\x1b[33m",
            "36" => "\x1b[36m",
            "31" => "\x1b[31m",
            "0" => "\x1b[0m",
            _ => "",
        }
    } else {
        ""
    }
}

fn format_duration(duration: std::time::Duration) -> String {
    if duration.as_secs_f64() < 1.0 {
        format!("{:.2}ms", duration.as_secs_f64() * 1_000.0)
    } else {
        format!("{:.2}s", duration.as_secs_f64())
    }
}
