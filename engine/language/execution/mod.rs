//! Runtime values and program execution.

mod bytecode;
pub mod evaluator;
mod interpreter;
mod numeric;
mod program;
pub mod values;
mod verifier;

pub use interpreter::{
    execute_expression, execute_expression_with_memory_limit, execute_program,
    execute_program_with_memory_limit, ExecutionError, DEFAULT_EXECUTION_MEMORY_LIMIT,
};
pub use values::Value;
