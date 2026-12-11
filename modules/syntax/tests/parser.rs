use pest::Parser;
use pxp_syntax::{Rule, SyntaxParser, parse};

#[test]
fn parses_a_function_returning_an_addition() {
    let pairs = parse("function main() { return 1 + 2; }").unwrap();

    assert_eq!(pairs.as_str(), "function main() { return 1 + 2; }");
    assert!(
        pairs
            .flatten()
            .any(|pair| pair.as_rule() == Rule::return_statement)
    );
}

#[test]
fn ignores_whitespace_and_comments() {
    let source = r#"
        // the entry point
        function main() /* body */ {
            return 1 + /* between terms */ 2;
        }
    "#;

    assert!(parse(source).is_ok());
}

#[test]
fn preserves_left_associative_addition_and_parentheses() {
    let pairs = parse("function main() { return (1 + 2) + 3; }").unwrap();
    let addition = pairs
        .flatten()
        .find(|pair| pair.as_rule() == Rule::addition)
        .unwrap();

    assert_eq!(addition.as_str(), "(1 + 2) + 3");
    assert_eq!(
        addition
            .into_inner()
            .filter(|pair| pair.as_rule() == Rule::primary)
            .count(),
        2
    );
}

#[test]
fn rejects_invalid_input() {
    assert!(parse("function main() { return 1 +; }").is_err());
}

#[test]
fn accepts_i64_boundaries_and_rejects_overflow() {
    assert!(parse("function main() { return 9223372036854775807; }").is_ok());
    assert!(parse("function main() { return -9223372036854775808; }").is_ok());
    assert!(parse("function main() { return 9223372036854775808; }").is_err());
    assert!(parse("function main() { return -9223372036854775809; }").is_err());
}

#[test]
fn exposes_the_generated_parser() {
    assert!(SyntaxParser::parse(Rule::program, "function main() { return 0; }").is_ok());
}

#[test]
fn parses_branching_and_switch_statements() {
    let source = r#"
        function main() {
            if ($value > 0) { return 1; } else if ($value == 0) {
                return 0;
            } else { return -1; }

            switch ($value) {
                case 1: return 10;
                case 2: return 20;
                default: return 0;
            }
        }
    "#;
    let pairs = parse(source).unwrap();
    let rules: Vec<_> = pairs.flatten().map(|pair| pair.as_rule()).collect();

    assert!(rules.contains(&Rule::if_statement));
    assert!(rules.contains(&Rule::else_clause));
    assert!(rules.contains(&Rule::switch_statement));
    assert!(rules.contains(&Rule::case_clause));
    assert!(rules.contains(&Rule::default_clause));
}

#[test]
fn parses_basic_loop_statements() {
    let source = r#"
        function main() {
            while ($value < 10) { continue; }
            do { break; } while ($value != 0);
            for ($index = 0; $index < 3; $index = $index + 1) { continue; }
            foreach ($items as $key => $item) { return $item; }
        }
    "#;
    let pairs = parse(source).unwrap();
    let rules: Vec<_> = pairs.flatten().map(|pair| pair.as_rule()).collect();

    assert!(rules.contains(&Rule::while_statement));
    assert!(rules.contains(&Rule::do_while_statement));
    assert!(rules.contains(&Rule::for_statement));
    assert!(rules.contains(&Rule::foreach_statement));
    assert!(rules.contains(&Rule::break_statement));
    assert!(rules.contains(&Rule::continue_statement));
}
