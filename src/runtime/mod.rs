//! Runtime execution for the first executable PXP slice.

pub mod phpt;

pub use phpt::{
    PhptError, PhptFileResult, PhptGroupReport, PhptParseError, PhptResult, PhptStatus, PhptTest,
    execute_phpt, execute_phpt_file, execute_phpt_files, normalize_php_tags, parse_phpt,
};

use std::fmt;

use pxp_bytecode::{VerifyError, verify};
use pxp_compiler::{BytecodeLoweringError, lower_to_bytecode, lower_to_hir, lower_to_mir};
use pxp_core::Value;
use pxp_syntax::{ParseProgramError, parse_program};
use pxp_vm::VmError;

/// Captures stdout emitted during source execution.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct OutputBuffer {
    contents: String,
    wrote: bool,
}

impl OutputBuffer {
    /// Appends text to stdout in execution order.
    pub fn append(&mut self, output: &str) {
        self.contents.push_str(output);
        self.wrote = true;
    }

    /// Returns the complete emitted stdout.
    pub fn as_str(&self) -> &str {
        &self.contents
    }

    /// Returns whether execution emitted at least one output statement.
    pub fn has_output(&self) -> bool {
        self.wrote
    }

    /// Returns the complete emitted stdout and releases the buffer.
    pub fn into_string(self) -> String {
        self.contents
    }
}

/// The value returned by source execution and the stdout it emitted.
pub struct ExecutionResult {
    /// The value returned by the `main` function, or null for output-only source.
    pub value: Value,
    /// Text written by top-level `echo` statements.
    pub output: OutputBuffer,
}

/// Errors produced while compiling and executing a source program.
#[derive(Debug)]
pub enum ExecuteError {
    /// The source could not be parsed.
    Parse(ParseProgramError),
    /// The source does not define a function named `main` when it contains functions.
    MissingMain,
    /// The source defines more than one function named `main`.
    DuplicateMain,
    /// The selected function could not be lowered to bytecode.
    Compilation(BytecodeLoweringError),
    /// The lowered bytecode failed verification.
    Verification(VerifyError),
    /// The verified bytecode failed during VM execution.
    Vm(VmError),
    /// A top-level echo used an expression outside the supported string subset.
    UnsupportedEcho,
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => write!(formatter, "parse error: {error}"),
            Self::MissingMain => formatter.write_str("missing function main"),
            Self::DuplicateMain => formatter.write_str("duplicate function main"),
            Self::Compilation(error) => write!(formatter, "compilation error: {error}"),
            Self::Verification(error) => write!(formatter, "verification error: {error:?}"),
            Self::Vm(error) => write!(formatter, "VM error: {error}"),
            Self::UnsupportedEcho => {
                formatter.write_str("only string expressions are supported by echo")
            }
        }
    }
}

impl std::error::Error for ExecuteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Compilation(error) => Some(error),
            Self::Vm(error) => Some(error),
            Self::MissingMain
            | Self::DuplicateMain
            | Self::Verification(_)
            | Self::UnsupportedEcho => None,
        }
    }
}

/// Compiles and executes the single supported source-level entry point.
pub fn execute_source(source: &str) -> Result<Value, ExecuteError> {
    Ok(execute_source_with_output(source)?.value)
}

/// Compiles and executes source, returning both its value and emitted stdout.
pub fn execute_source_with_output(source: &str) -> Result<ExecutionResult, ExecuteError> {
    let program = parse_program(source).map_err(ExecuteError::Parse)?;
    let mut output = OutputBuffer::default();
    for statement in &program.statements {
        match statement {
            pxp_syntax::Statement::Echo(pxp_syntax::Expression::String(value)) => {
                output.append(value);
            }
            pxp_syntax::Statement::Echo(_) => return Err(ExecuteError::UnsupportedEcho),
            pxp_syntax::Statement::Return(_) => unreachable!("top-level return is not parsed"),
        }
    }

    let mut main = program
        .functions
        .iter()
        .filter(|function| function.name == "main");
    let function = match (main.next(), main.next()) {
        (None, None) if !program.functions.is_empty() || program.statements.is_empty() => {
            return Err(ExecuteError::MissingMain);
        }
        (None, None) => {
            return Ok(ExecutionResult {
                value: Value::null(),
                output,
            });
        }
        (None, Some(_)) => unreachable!("the second main cannot exist without the first"),
        (Some(_), Some(_)) => return Err(ExecuteError::DuplicateMain),
        (Some(function), None) => function,
    };

    let program = pxp_syntax::Program {
        statements: vec![],
        functions: vec![function.clone()],
    };
    let hir = lower_to_hir(&program);
    let mir = lower_to_mir(&hir);
    let function = &mir.functions[0];
    let register_count = u8::try_from(function.registers).map_err(|_| {
        ExecuteError::Compilation(BytecodeLoweringError::RegisterCountOutOfRange {
            register_count: function.registers,
        })
    })?;
    let words = lower_to_bytecode(function).map_err(ExecuteError::Compilation)?;
    let bytecode = verify(&words, register_count).map_err(ExecuteError::Verification)?;
    let value = pxp_vm::execute(&bytecode).map_err(ExecuteError::Vm)?;
    Ok(ExecutionResult { value, output })
}
