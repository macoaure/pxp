//! Pest parser for the initial source-language subset.

use pest::Parser;
use pest::error::{Error, ErrorVariant};
use pest::iterators::Pairs;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar/whitespace.pest"]
#[grammar = "grammar/identifiers.pest"]
#[grammar = "grammar/literals.pest"]
#[grammar = "grammar/expressions.pest"]
#[grammar = "grammar/statements.pest"]
#[grammar = "grammar/control.pest"]
#[grammar = "grammar/loops.pest"]
#[grammar = "grammar/functions.pest"]
#[grammar = "grammar/program.pest"]
/// Parser generated from the modular syntax grammar.
pub struct SyntaxParser;

/// Parses a source program into Pest pairs without lowering it to the AST.
pub fn parse(source: &str) -> Result<Pairs<'_, Rule>, Error<Rule>> {
    let pairs = SyntaxParser::parse(Rule::program, source)?;
    for pair in pairs.clone().flatten() {
        if pair.as_rule() == Rule::integer && pair.as_str().parse::<i64>().is_err() {
            return Err(Error::new_from_span(
                ErrorVariant::CustomError {
                    message: "integer literal is outside the i64 range".into(),
                },
                pair.as_span(),
            ));
        }
    }
    Ok(pairs)
}
