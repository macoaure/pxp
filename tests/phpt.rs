use pxp::runtime::phpt::{
    PhptParseError, PhptStatus, execute_phpt, normalize_php_tags, parse_phpt,
};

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
fn classifies_unsupported_sections() {
    for section in ["EXPECTF", "POST", "INI", "CLEAN"] {
        let input =
            format!("--TEST--\ntest\n--FILE--\n{FILE}--{section}--\nvalue\n--EXPECT--\n42\n");
        assert!(matches!(
            execute_phpt(&input).unwrap().status,
            PhptStatus::Unsupported(_)
        ));
    }
}
