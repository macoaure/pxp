use pxp::runtime::{ExecuteError, execute_source};

const SOURCE: &str = "function main() { return 20 + 22; }";

#[test]
fn executes_source_to_42() {
    assert_eq!(execute_source(SOURCE).unwrap().as_int(), Some(42));
}

#[test]
fn rejects_missing_main() {
    assert!(matches!(
        execute_source("function other() { return 42; }"),
        Err(ExecuteError::MissingMain)
    ));
}

#[test]
fn rejects_duplicate_main() {
    assert!(matches!(
        execute_source("function main() { return 20; } function main() { return 22; }"),
        Err(ExecuteError::DuplicateMain)
    ));
}
