use pxp::runtime::{ExecuteError, execute_source, execute_source_with_output};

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

#[test]
fn executes_top_level_echoes_into_output() {
    let result = execute_source_with_output(r#"echo "Hello"; echo " world";"#).unwrap();

    assert_eq!(result.value.as_int(), None);
    assert_eq!(result.output.as_str(), "Hello world");
}

#[test]
fn preserves_output_when_main_returns_an_integer() {
    let result =
        execute_source_with_output(r#"echo "before"; function main() { return 20 + 22; }"#)
            .unwrap();

    assert_eq!(result.value.as_int(), Some(42));
    assert_eq!(result.output.as_str(), "before");
}

#[test]
fn rejects_non_string_echo() {
    assert!(matches!(
        execute_source_with_output("echo 42;"),
        Err(ExecuteError::UnsupportedEcho)
    ));
}
