//! Entry point for parsing PXP source with the declarative grammar.

use pest::Parser as PestParser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "engine/language/syntax/grammar/pxp.pest"]
#[grammar = "engine/language/syntax/grammar/lexical.pest"]
#[grammar = "engine/language/syntax/grammar/expressions.pest"]
#[grammar = "engine/language/syntax/grammar/literals.pest"]
#[grammar = "engine/language/syntax/grammar/statements.pest"]
struct PxpParser;

pub use self::Rule as SyntaxRule;

pub fn parse(
    source: &str,
) -> Result<pest::iterators::Pairs<'_, SyntaxRule>, pest::error::Error<SyntaxRule>> {
    PxpParser::parse(SyntaxRule::program, source)
}

pub fn parse_expression(
    source: &str,
) -> Result<pest::iterators::Pairs<'_, SyntaxRule>, pest::error::Error<SyntaxRule>> {
    PxpParser::parse(SyntaxRule::expression_input, source)
}
