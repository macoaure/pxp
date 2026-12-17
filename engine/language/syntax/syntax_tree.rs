//! Syntax tree node definitions and construction from the Pest grammar.

use pest::iterators::Pair;

use super::parser::{parse as parse_source, parse_expression, SyntaxRule};

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Variable(String),
    Assign {
        name: String,
        value: Box<Self>,
    },
    Unary {
        operator: String,
        operand: Box<Self>,
    },
    Binary {
        operator: String,
        left: Box<Self>,
        right: Box<Self>,
    },
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Echo(Vec<Expression>),
    Expression(Expression),
    If {
        branches: Vec<(Expression, Vec<Statement>)>,
        otherwise: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    For {
        initializers: Vec<Expression>,
        condition: Option<Expression>,
        increments: Vec<Expression>,
        body: Vec<Statement>,
    },
    Break,
    Continue,
}

pub fn parse(source: &str) -> Result<Expression, String> {
    let pairs = parse_expression(source).map_err(|error| error.to_string())?;
    let expression = pairs
        .into_iter()
        .next()
        .and_then(|input| input.into_inner().next())
        .ok_or_else(|| "expected an expression".to_owned())?;
    build_expression(expression)
}

pub fn parse_program(source: &str) -> Result<Vec<Statement>, String> {
    let pairs = parse_source(source).map_err(|error| error.to_string())?;
    let program = pairs
        .into_iter()
        .next()
        .ok_or_else(|| "expected a program".to_owned())?;
    program
        .into_inner()
        .filter(|pair| pair.as_rule() == SyntaxRule::statement)
        .map(build_statement)
        .collect()
}

fn build_statement(pair: Pair<'_, SyntaxRule>) -> Result<Statement, String> {
    if pair.as_rule() == SyntaxRule::statement {
        return build_statement(
            pair.into_inner()
                .next()
                .ok_or_else(|| "expected a statement".to_owned())?,
        );
    }
    let rule = pair.as_rule();
    let source = pair.as_str().to_owned();
    let mut children = pair.into_inner();
    match rule {
        SyntaxRule::echo_statement => children
            .filter(|p| p.as_rule() == SyntaxRule::expression)
            .map(build_expression)
            .collect::<Result<Vec<_>, _>>()
            .map(Statement::Echo),
        SyntaxRule::expression_statement => children
            .next()
            .ok_or_else(|| "expected an expression".to_owned())
            .and_then(build_expression)
            .map(Statement::Expression),
        SyntaxRule::block => Err("a block is only valid as a control-flow body".into()),
        SyntaxRule::if_statement => {
            let mut branches = Vec::new();
            let mut otherwise = Vec::new();
            let mut children = children.collect::<Vec<_>>().into_iter();
            let _ = children.next(); // if keyword
            loop {
                let condition = build_expression(
                    children
                        .next()
                        .ok_or_else(|| "expected branch condition".to_owned())?,
                )?;
                let body = build_body(
                    children
                        .next()
                        .ok_or_else(|| "expected branch body".to_owned())?,
                )?;
                branches.push((condition, body));
                match children.next() {
                    Some(keyword) if keyword.as_rule() == SyntaxRule::elseif_keyword => continue,
                    Some(keyword) if keyword.as_rule() == SyntaxRule::else_keyword => {
                        otherwise = build_body(
                            children
                                .next()
                                .ok_or_else(|| "expected else body".to_owned())?,
                        )?;
                        break;
                    }
                    None => break,
                    _ => return Err("invalid conditional syntax tree".into()),
                }
            }
            Ok(Statement::If {
                branches,
                otherwise,
            })
        }
        SyntaxRule::while_statement => {
            let mut condition = None;
            let mut body = Vec::new();
            for child in children {
                match child.as_rule() {
                    SyntaxRule::expression => condition = Some(build_expression(child)?),
                    SyntaxRule::body => body = build_body(child)?,
                    _ => {}
                }
            }
            Ok(Statement::While {
                condition: condition.ok_or_else(|| "expected while condition".to_owned())?,
                body,
            })
        }
        SyntaxRule::for_statement => {
            let mut initializers = Vec::new();
            let mut condition = None;
            let mut increments = Vec::new();
            let mut body = Vec::new();
            for child in children {
                let rule = child.as_rule();
                match rule {
                    SyntaxRule::for_initializers | SyntaxRule::for_increments => {
                        let values = child
                            .into_inner()
                            .flat_map(|p| p.into_inner())
                            .filter(|p| p.as_rule() == SyntaxRule::expression)
                            .map(build_expression)
                            .collect::<Result<Vec<_>, _>>()?;
                        if rule == SyntaxRule::for_initializers {
                            initializers = values;
                        } else {
                            increments = values;
                        }
                    }
                    SyntaxRule::expression_list => {
                        let values = child
                            .into_inner()
                            .filter(|p| p.as_rule() == SyntaxRule::expression)
                            .map(build_expression)
                            .collect::<Result<Vec<_>, _>>()?;
                        initializers = values;
                    }
                    SyntaxRule::expression => condition = Some(build_expression(child)?),
                    SyntaxRule::body => body = build_body(child)?,
                    _ => {}
                }
            }
            Ok(Statement::For {
                initializers,
                condition,
                increments,
                body,
            })
        }
        SyntaxRule::break_statement => Ok(Statement::Break),
        SyntaxRule::continue_statement => Ok(Statement::Continue),
        _ => Err(format!("unsupported statement: {source}")),
    }
}

fn build_body(pair: Pair<'_, SyntaxRule>) -> Result<Vec<Statement>, String> {
    match pair.as_rule() {
        SyntaxRule::block => pair
            .into_inner()
            .filter(|p| p.as_rule() == SyntaxRule::statement)
            .map(build_statement)
            .collect(),
        SyntaxRule::body => pair
            .into_inner()
            .next()
            .ok_or_else(|| "expected statement body".to_owned())
            .and_then(build_body),
        SyntaxRule::statement => build_statement(pair).map(|statement| vec![statement]),
        _ => Err("expected statement body".to_owned()),
    }
}

fn build_expression(pair: Pair<'_, SyntaxRule>) -> Result<Expression, String> {
    match pair.as_rule() {
        SyntaxRule::expression => build_expression(
            pair.into_inner()
                .next()
                .ok_or_else(|| "expected an expression".to_owned())?,
        ),
        SyntaxRule::assignment => {
            let mut children = pair.into_inner();
            let left = build_expression(
                children
                    .next()
                    .ok_or_else(|| "expected assignment target".to_owned())?,
            )?;
            if let Some(value) = children.next() {
                let name = match left {
                    Expression::Variable(name) => name,
                    _ => return Err("assignment target must be a variable".into()),
                };
                Ok(Expression::Assign {
                    name,
                    value: Box::new(build_expression(value)?),
                })
            } else {
                Ok(left)
            }
        }
        SyntaxRule::logical_or
        | SyntaxRule::logical_and
        | SyntaxRule::equality
        | SyntaxRule::comparison
        | SyntaxRule::concat
        | SyntaxRule::term
        | SyntaxRule::factor => build_binary(pair),
        SyntaxRule::unary => {
            let mut operators = Vec::new();
            let mut operand = None;
            for child in pair.into_inner() {
                if child.as_rule() == SyntaxRule::unary_operator {
                    operators.push(child.as_str().to_owned());
                } else {
                    operand = Some(child);
                }
            }
            let mut expression =
                build_expression(operand.ok_or_else(|| "expected an operand".to_owned())?)?;
            for operator in operators.into_iter().rev() {
                expression = Expression::Unary {
                    operator,
                    operand: Box::new(expression),
                };
            }
            Ok(expression)
        }
        SyntaxRule::primary => build_expression(
            pair.into_inner()
                .next()
                .ok_or_else(|| "expected an expression".to_owned())?,
        ),
        SyntaxRule::number => parse_number(pair.as_str()),
        SyntaxRule::boolean => {
            Ok(Expression::Boolean(pair.into_inner().next().is_some_and(
                |keyword| keyword.as_rule() == SyntaxRule::true_keyword,
            )))
        }
        SyntaxRule::null => Ok(Expression::Null),
        SyntaxRule::string => parse_string(pair.as_str()),
        SyntaxRule::variable => Ok(Expression::Variable(pair.as_str()[1..].to_owned())),
        SyntaxRule::name | SyntaxRule::call => {
            Ok(Expression::Unsupported(pair.as_str().to_owned()))
        }
        rule => Err(format!("unsupported syntax: {rule:?}")),
    }
}

fn build_binary(pair: Pair<'_, SyntaxRule>) -> Result<Expression, String> {
    let mut children = pair.into_inner();
    let mut expression = build_expression(
        children
            .next()
            .ok_or_else(|| "expected an expression".to_owned())?,
    )?;
    while let Some(operator) = children.next() {
        let right = build_expression(
            children
                .next()
                .ok_or_else(|| "expected a right operand".to_owned())?,
        )?;
        expression = Expression::Binary {
            operator: operator.as_str().to_owned(),
            left: Box::new(expression),
            right: Box::new(right),
        };
    }
    Ok(expression)
}

fn parse_number(text: &str) -> Result<Expression, String> {
    let normalized = text.replace('_', "");
    if normalized.contains('.') || normalized.contains('e') || normalized.contains('E') {
        return normalized
            .parse::<f64>()
            .map(Expression::Float)
            .map_err(|_| format!("invalid number: {text}"));
    }
    let (digits, radix) = if let Some(d) = normalized
        .strip_prefix("0x")
        .or_else(|| normalized.strip_prefix("0X"))
    {
        (d, 16)
    } else if let Some(d) = normalized
        .strip_prefix("0b")
        .or_else(|| normalized.strip_prefix("0B"))
    {
        (d, 2)
    } else if let Some(d) = normalized
        .strip_prefix("0o")
        .or_else(|| normalized.strip_prefix("0O"))
    {
        (d, 8)
    } else {
        (normalized.as_str(), 10)
    };
    if radix == 10 {
        digits
            .parse::<i64>()
            .map(Expression::Integer)
            .or_else(|_| digits.parse::<f64>().map(Expression::Float))
            .map_err(|_| format!("invalid number: {text}"))
    } else {
        u64::from_str_radix(digits, radix)
            .map(|v| {
                i64::try_from(v)
                    .map(Expression::Integer)
                    .unwrap_or_else(|_| Expression::Float(v as f64))
            })
            .map_err(|_| format!("integer is out of range: {text}"))
    }
}

fn parse_string(text: &str) -> Result<Expression, String> {
    let quote = text
        .chars()
        .next()
        .ok_or_else(|| "empty string literal".to_owned())?;
    let inner = &text[1..text.len() - 1];
    let mut value = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some(next) if next == quote || next == '\\' || (quote == '"' && next == '$') => {
                    value.push(next)
                }
                Some(next) => {
                    value.push('\\');
                    value.push(next);
                }
                None => return Err("unterminated string escape".into()),
            }
        } else {
            if quote == '"' && ch == '$' {
                return Err("double-quoted string interpolation is unsupported".into());
            }
            value.push(ch);
        }
    }
    Ok(Expression::String(value))
}
