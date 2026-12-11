//! AST-to-MIR compiler pipeline for the initial PXP language subset.

mod hir;
mod lowering;
mod mir;

pub use hir::{HirExpression, HirFunction, HirProgram, HirStatement};
pub use lowering::{lower_to_hir, lower_to_mir};
pub use mir::{Instruction, MirFunction, MirProgram, Register};
