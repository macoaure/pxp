use std::fmt;

use super::{bytecode, values::Value, verifier};
use crate::language::memory::MemoryBudget;
use crate::language::syntax::syntax_tree::parse;

mod dispatch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionError(pub String);
impl fmt::Display for ExecutionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl std::error::Error for ExecutionError {}

/// Parses, compiles, verifies, and executes one arithmetic expression.
pub fn execute_expression(source: &str) -> Result<Value, ExecutionError> {
    execute_expression_with_memory_limit(source, DEFAULT_EXECUTION_MEMORY_LIMIT)
}

/// Parses and executes a PHP-style program and returns its emitted output.
pub fn execute_program(source: &str) -> Result<String, ExecutionError> {
    execute_program_with_memory_limit(source, DEFAULT_EXECUTION_MEMORY_LIMIT)
}

/// Executes a program with a per-request bytecode memory limit.
pub fn execute_program_with_memory_limit(
    source: &str,
    limit: usize,
) -> Result<String, ExecutionError> {
    if source.len() > limit {
        return Err(ExecutionError("execution memory limit exceeded".into()));
    }
    let budget = MemoryBudget::new(limit);
    super::program::execute(source, &budget).map_err(ExecutionError)
}

/// Maximum bytes accounted for by one default expression execution.
pub const DEFAULT_EXECUTION_MEMORY_LIMIT: usize = 16 * 1024 * 1024;

/// Parses, compiles, verifies, and executes with a per-request memory limit.
pub fn execute_expression_with_memory_limit(
    source: &str,
    limit: usize,
) -> Result<Value, ExecutionError> {
    if source.len() > limit {
        return Err(ExecutionError("execution memory limit exceeded".into()));
    }
    let budget = MemoryBudget::new(limit);
    let expression = parse(source).map_err(ExecutionError)?;
    let program = bytecode::compile(&expression, &budget).map_err(ExecutionError)?;
    verifier::verify(&program, &budget).map_err(ExecutionError)?;
    dispatch::run(&program, &budget).map_err(ExecutionError)
}
