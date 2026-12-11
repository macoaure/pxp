//! Minimal parser and executor for PHPT tests.

use std::{collections::BTreeMap, fmt};

use super::{ExecuteError, execute_source};

/// A parsed PHPT file, retaining every section and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhptTest {
    /// Section names and their contents.
    pub sections: BTreeMap<String, String>,
}

impl PhptTest {
    /// Returns a section by its exact name.
    pub fn section(&self, name: &str) -> Option<&str> {
        self.sections.get(name).map(String::as_str)
    }
}

/// Errors found while parsing a PHPT file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhptParseError {
    /// A line before the first section or an invalid section header was found.
    Malformed { line: usize },
    /// A section header was repeated.
    DuplicateSection { name: String, line: usize },
    /// A required section is absent.
    MissingSection { name: &'static str },
}

impl fmt::Display for PhptParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed { line } => write!(formatter, "malformed PHPT at line {line}"),
            Self::DuplicateSection { name, line } => {
                write!(formatter, "duplicate PHPT section {name} at line {line}")
            }
            Self::MissingSection { name } => write!(formatter, "missing PHPT section {name}"),
        }
    }
}

impl std::error::Error for PhptParseError {}

/// Parses the section-based PHPT format.
pub fn parse_phpt(input: &str) -> Result<PhptTest, PhptParseError> {
    let mut sections = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut content_start = 0;
    let mut offset = 0;

    for (line_number, line_with_ending) in input.split_inclusive('\n').enumerate() {
        let line = line_number + 1;
        let line_text = line_with_ending.trim_end_matches(['\r', '\n']);
        if let Some(name) = section_name(line_text) {
            if let Some(previous) = current.take()
                && sections
                    .insert(previous.clone(), input[content_start..offset].to_owned())
                    .is_some()
            {
                return Err(PhptParseError::DuplicateSection {
                    name: previous,
                    line,
                });
            }
            if sections.contains_key(name) {
                return Err(PhptParseError::DuplicateSection {
                    name: name.to_owned(),
                    line,
                });
            }
            current = Some(name.to_owned());
            content_start = offset + line_with_ending.len();
        } else if current.is_none() && !line_text.is_empty() {
            return Err(PhptParseError::Malformed { line });
        }
        offset += line_with_ending.len();
    }

    if let Some(name) = current {
        sections.insert(name, input[content_start..].to_owned());
    }

    for name in ["TEST", "FILE"] {
        if !sections.contains_key(name) {
            return Err(PhptParseError::MissingSection { name });
        }
    }
    if !sections.contains_key("EXPECT") && !sections.contains_key("EXPECTF") {
        return Err(PhptParseError::MissingSection {
            name: "EXPECT/EXPECTF",
        });
    }
    Ok(PhptTest { sections })
}

fn section_name(line: &str) -> Option<&str> {
    let name = line.strip_prefix("--")?.strip_suffix("--")?;
    (!name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'))
    .then_some(name)
}

/// Removes only the PHP wrapper tags understood by the current source parser.
pub fn normalize_php_tags(source: &str) -> &str {
    let source = source.strip_prefix("<?php").unwrap_or(source);
    if let Some(index) = source.rfind("?>")
        && source[index + 2..].trim().is_empty()
    {
        &source[..index]
    } else {
        source
    }
}

/// The honest outcome of running a PHPT in the supported subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhptStatus {
    /// The integer output matched EXPECT exactly.
    Pass,
    /// SKIPIF was present and was not evaluated.
    Skip(String),
    /// The test uses a section that this runtime does not implement.
    Unsupported(String),
    /// EXPECT did not match the output.
    Fail { expected: String, actual: String },
}

/// The result of executing a valid PHPT file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhptResult {
    /// The TEST section content.
    pub name: String,
    /// The classified result.
    pub status: PhptStatus,
}

/// Errors other than a classified PHPT test result.
#[derive(Debug)]
pub enum PhptError {
    /// The PHPT could not be parsed or lacked required sections.
    Parse(PhptParseError),
    /// The FILE section could not be executed by the source pipeline.
    Execute(ExecuteError),
    /// The supported source subset returned a non-integer value.
    NonIntegerOutput,
}

impl fmt::Display for PhptError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => write!(formatter, "{error}"),
            Self::Execute(error) => write!(formatter, "{error}"),
            Self::NonIntegerOutput => formatter.write_str("PHPT FILE returned a non-integer value"),
        }
    }
}

impl std::error::Error for PhptError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Execute(error) => Some(error),
            Self::NonIntegerOutput => None,
        }
    }
}

/// Parses and executes one PHPT using the currently supported source subset.
pub fn execute_phpt(input: &str) -> Result<PhptResult, PhptError> {
    let test = parse_phpt(input).map_err(PhptError::Parse)?;
    let name = test.section("TEST").unwrap_or_default().to_owned();
    if test.section("SKIPIF").is_some() {
        return Ok(PhptResult {
            name,
            status: PhptStatus::Skip("SKIPIF is deferred".to_owned()),
        });
    }
    for section in [
        "POST",
        "POST_RAW",
        "GET",
        "COOKIE",
        "ARGS",
        "ENV",
        "CGI",
        "REQUEST",
        "INI",
        "CLEAN",
        "EXPECTREGEX",
        "EXPECT_EXTERNAL",
    ] {
        if test.section(section).is_some() {
            return Ok(PhptResult {
                name,
                status: PhptStatus::Unsupported(format!("{section} is deferred")),
            });
        }
    }
    if test.section("EXPECTF").is_some() {
        return Ok(PhptResult {
            name,
            status: PhptStatus::Unsupported("EXPECTF is unsupported".to_owned()),
        });
    }

    let value = execute_source(normalize_php_tags(test.section("FILE").unwrap_or_default()))
        .map_err(PhptError::Execute)?;
    let actual = value
        .as_int()
        .map(|integer| format!("{integer}\n"))
        .ok_or(PhptError::NonIntegerOutput)?;
    let expected = test.section("EXPECT").unwrap_or_default().to_owned();
    let status = if actual == expected {
        PhptStatus::Pass
    } else {
        PhptStatus::Fail { expected, actual }
    };
    Ok(PhptResult { name, status })
}
