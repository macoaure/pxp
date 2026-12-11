//! Pest parser for the initial source-language subset.

use pest::Parser;
use pest::error::{Error, ErrorVariant};
use pest::iterators::{Pair, Pairs};
use pest_derive::Parser;

use crate::{Expression, Function, Program, Statement};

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

/// An error produced while parsing source into the public syntax tree.
#[derive(Debug)]
pub enum ParseProgramError {
    /// The source does not match the Pest grammar, or contains an overflowing integer.
    Pest(Error<Rule>),
    /// The source matches the grammar but uses syntax not represented by the AST.
    UnsupportedSyntax {
        /// The grammar rule containing the unsupported syntax.
        rule: Rule,
        /// The byte range of the unsupported syntax in the source.
        start: usize,
        /// The exclusive end byte offset of the unsupported syntax.
        end: usize,
    },
}

impl std::fmt::Display for ParseProgramError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pest(error) => write!(formatter, "{error}"),
            Self::UnsupportedSyntax { rule, start, end } => write!(
                formatter,
                "syntax rule {rule:?} at bytes {start}..{end} is not supported by the AST"
            ),
        }
    }
}

impl std::error::Error for ParseProgramError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Pest(error) => Some(error),
            Self::UnsupportedSyntax { .. } => None,
        }
    }
}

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

/// Parses the supported executable subset into the public syntax tree.
pub fn parse_program(source: &str) -> Result<Program, ParseProgramError> {
    let pairs = parse(source).map_err(ParseProgramError::Pest)?;
    let program = pairs
        .into_iter()
        .next()
        .ok_or_else(|| unreachable!("program parsing always returns a program pair"))?;

    let mut statements = Vec::new();
    let mut functions = Vec::new();
    for item in program
        .into_inner()
        .filter(|pair| pair.as_rule() != Rule::EOI)
    {
        let item = item.into_inner().next().unwrap();
        match item.as_rule() {
            Rule::top_level_statement => {
                statements.push(lower_statement(source, item.into_inner().next().unwrap())?)
            }
            Rule::function => functions.push(lower_function(source, item)?),
            _ => unreachable!("valid program item has a statement or function"),
        }
    }
    Ok(Program {
        statements,
        functions,
    })
}

fn lower_function(source: &str, pair: Pair<'_, Rule>) -> Result<Function, ParseProgramError> {
    if pair.as_rule() != Rule::function {
        return Err(unsupported(pair));
    }

    let mut inner = pair.into_inner();
    let name = inner
        .next()
        .filter(|pair| pair.as_rule() == Rule::identifier)
        .ok_or_else(|| unreachable!("valid function has an identifier"))?
        .as_str()
        .to_owned();
    let block = inner
        .next()
        .filter(|pair| pair.as_rule() == Rule::block)
        .ok_or_else(|| unreachable!("valid function has a block"))?;

    let body = block
        .into_inner()
        .map(|pair| lower_statement(source, pair))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Function { name, body })
}

fn lower_statement(source: &str, pair: Pair<'_, Rule>) -> Result<Statement, ParseProgramError> {
    if pair.as_rule() == Rule::statement {
        return lower_statement(
            source,
            pair.into_inner()
                .next()
                .ok_or_else(|| unreachable!("valid statement has an inner statement"))?,
        );
    }
    let rule = pair.as_rule();
    let expression = pair
        .clone()
        .into_inner()
        .next()
        .ok_or_else(|| unreachable!("valid statement has an expression"))?;
    match rule {
        Rule::return_statement => Ok(Statement::Return(lower_expression(source, expression)?)),
        Rule::echo_statement => Ok(Statement::Echo(lower_expression(source, expression)?)),
        _ => Err(unsupported(pair)),
    }
}

fn lower_expression(source: &str, pair: Pair<'_, Rule>) -> Result<Expression, ParseProgramError> {
    match pair.as_rule() {
        Rule::expression => lower_expression(
            source,
            pair.into_inner()
                .next()
                .ok_or_else(|| unreachable!("valid expression has an inner expression"))?,
        ),
        Rule::comparison => {
            let mut inner = pair.into_inner();
            let addition = inner
                .next()
                .ok_or_else(|| unreachable!("valid comparison has an addition"))?;
            if inner.next().is_some() {
                return Err(unsupported(addition));
            }
            lower_expression(source, addition)
        }
        Rule::addition => {
            let primaries: Vec<_> = pair
                .clone()
                .into_inner()
                .filter(|pair| pair.as_rule() == Rule::primary)
                .collect();
            if primaries.len() == 1 {
                return lower_expression(source, primaries.into_iter().next().unwrap());
            }

            let mut expression = lower_expression(source, primaries[0].clone())?;
            for window in primaries.windows(2) {
                let operator = operator_between(
                    source,
                    window[0].as_span().end(),
                    window[1].as_span().start(),
                );
                if operator != Some('+') {
                    return Err(unsupported(pair));
                }
                expression = Expression::Add(
                    Box::new(expression),
                    Box::new(lower_expression(source, window[1].clone())?),
                );
            }
            Ok(expression)
        }
        Rule::primary => {
            let inner = pair
                .into_inner()
                .next()
                .ok_or_else(|| unreachable!("valid primary has an inner expression"))?;
            lower_expression(source, inner)
        }
        Rule::integer => pair
            .as_str()
            .parse()
            .map(Expression::Integer)
            .map_err(|_| unsupported(pair)),
        Rule::string => decode_string(pair),
        _ => Err(unsupported(pair)),
    }
}

fn decode_string(pair: Pair<'_, Rule>) -> Result<Expression, ParseProgramError> {
    let value = &pair.as_str()[1..pair.as_str().len() - 1];
    let mut decoded = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(character) = chars.next() {
        if character != '\\' {
            decoded.push(character);
            continue;
        }
        let escaped = chars.next().ok_or_else(|| unsupported(pair.clone()))?;
        decoded.push(match escaped {
            '"' => '"',
            '\\' => '\\',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            _ => return Err(unsupported(pair)),
        });
    }
    Ok(Expression::String(decoded))
}

fn unsupported(pair: Pair<'_, Rule>) -> ParseProgramError {
    let span = pair.as_span();
    ParseProgramError::UnsupportedSyntax {
        rule: pair.as_rule(),
        start: span.start(),
        end: span.end(),
    }
}

fn operator_between(source: &str, start: usize, end: usize) -> Option<char> {
    let bytes = source.as_bytes();
    let mut index = start;
    while index < end {
        if bytes[index].is_ascii_whitespace() {
            index += 1;
        } else if bytes[index..].starts_with(b"//") {
            index += 2;
            while index < end && bytes[index] != b'\n' && bytes[index] != b'\r' {
                index += 1;
            }
        } else if bytes[index..].starts_with(b"/*") {
            index += 2;
            while index + 1 < end && !bytes[index..].starts_with(b"*/") {
                index += 1;
            }
            index = (index + 2).min(end);
        } else {
            return Some(bytes[index] as char);
        }
    }
    None
}
