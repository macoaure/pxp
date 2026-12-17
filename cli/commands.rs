//! PXP CLI command definitions and dispatch.

use pxp::language::execution::{execute_expression, execute_program};

pub fn run() -> Result<(), (i32, String)> {
    let mut arguments = std::env::args().skip(1);
    match (arguments.next().as_deref(), arguments.next()) {
        (Some("--eval"), Some(expression)) if arguments.next().is_none() => {
            execute_expression(&expression)
                .map(|value| println!("{value}"))
                .map_err(|error| (1, error.to_string()))
        }
        (Some("--run"), Some(path)) if arguments.next().is_none() => {
            let source = std::fs::read_to_string(&path)
                .map_err(|error| (1, format!("unable to read {path}: {error}")))?;
            execute_program(&source)
                .map(|output| print!("{output}"))
                .map_err(|error| (1, error.to_string()))
        }
        _ => Err((
            2,
            "usage: pxp --eval '<expression>' | --run <file>".to_owned(),
        )),
    }
}
