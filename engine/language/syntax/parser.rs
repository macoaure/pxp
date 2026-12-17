//! Entry point for parsing PXP source with the declarative grammar.

use pest::Parser as PestParser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "engine/language/syntax/pxp.pest"]
struct PxpParser;

pub use self::Rule as SyntaxRule;

pub fn parse(
    source: &str,
) -> Result<pest::iterators::Pairs<'_, SyntaxRule>, pest::error::Error<SyntaxRule>> {
    PxpParser::parse(SyntaxRule::program, source)
}
