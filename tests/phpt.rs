use pxp::runtime::phpt::{
    PhptParseError, PhptStatus, execute_phpt, execute_phpt_files, normalize_php_tags, parse_phpt,
};
use std::path::PathBuf;

const FILE: &str = "<?php\nfunction main() { return 20 + 22; }\n?>\n";

#[test]
fn parses_sections_and_preserves_content() {
    let test = parse_phpt("--TEST--\naddition\n--FILE--\ncode\n--EXPECT--\n42\n").unwrap();
    assert_eq!(test.section("TEST"), Some("addition\n"));
    assert_eq!(test.section("FILE"), Some("code\n"));
    assert_eq!(test.section("EXPECT"), Some("42\n"));
}

#[test]
fn normalizes_only_php_wrapper_tags() {
    assert_eq!(
        normalize_php_tags(FILE),
        "\nfunction main() { return 20 + 22; }\n"
    );
    assert_eq!(
        normalize_php_tags("function main() {}"),
        "function main() {}"
    );
}

#[test]
fn matches_exact_expect_output() {
    let result = execute_phpt(&format!(
        "--TEST--\naddition\n--FILE--\n{FILE}--EXPECT--\n42\n"
    ))
    .unwrap();
    assert_eq!(result.status, PhptStatus::Pass);
    let result = execute_phpt(&format!(
        "--TEST--\naddition\n--FILE--\n{FILE}--EXPECT--\n43\n"
    ))
    .unwrap();
    assert!(matches!(result.status, PhptStatus::Fail { .. }));
}

#[test]
fn matches_exact_expect_against_echoed_stdout() {
    let result = execute_phpt(
        "--TEST--\necho\n--FILE--\n<?php echo \"Hello World\"; ?>\n--EXPECT--\nHello World\n",
    )
    .unwrap();

    assert_eq!(result.status, PhptStatus::Pass);
}

#[test]
fn rejects_missing_sections() {
    assert_eq!(
        parse_phpt("--TEST--\nonly test\n"),
        Err(PhptParseError::MissingSection { name: "FILE" })
    );
    assert_eq!(
        parse_phpt("--TEST--\ntest\n--FILE--\ncode\n"),
        Err(PhptParseError::MissingSection {
            name: "EXPECT/EXPECTF"
        })
    );
}

#[test]
fn preserves_boundary_lines_inside_post_raw() {
    let input = "--TEST--\nmultipart\n--POST_RAW--\n--boundary\nbody\n--boundary--\n--FILE--\ncode\n--EXPECT--\n42\n";

    let test = parse_phpt(input).unwrap();
    assert_eq!(
        test.section("POST_RAW"),
        Some("--boundary\nbody\n--boundary--\n")
    );
}

#[test]
fn classifies_unsupported_sections() {
    for section in ["EXPECTF", "POST", "POST_RAW", "INI", "CLEAN"] {
        let input =
            format!("--TEST--\ntest\n--FILE--\n{FILE}--{section}--\nvalue\n--EXPECT--\n42\n");
        assert!(matches!(
            execute_phpt(&input).unwrap().status,
            PhptStatus::Unsupported(_)
        ));
    }
}

#[test]
fn executes_a_group_and_keeps_results_in_input_order() {
    let paths = [
        PathBuf::from("/missing/first.phpt"),
        PathBuf::from("/missing/second.phpt"),
    ];
    let report = execute_phpt_files(&paths);

    assert_eq!(report.files.len(), 2);
    assert_eq!(report.files[0].path, paths[0]);
    assert_eq!(report.files[1].path, paths[1]);
    assert_eq!(report.error_count(), 2);
}
