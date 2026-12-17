use super::bytecode::{Instruction, Program};
use crate::language::memory::{AllocationDomain, MemoryBudget};

pub(super) fn verify(program: &Program, budget: &MemoryBudget) -> Result<(), String> {
    let memory = budget
        .reserve_in(AllocationDomain::GcWorklist, program.register_count)
        .map_err(|error| error.to_string())?;
    let mut initialized = Vec::new();
    initialized
        .try_reserve_exact(program.register_count)
        .map_err(|_| "unable to allocate verifier state".to_owned())?;
    initialized.resize(program.register_count, false);
    for instruction in &program.instructions {
        let (destination, inputs): (usize, [Option<usize>; 2]) = match instruction {
            Instruction::LoadInteger { destination, .. }
            | Instruction::LoadFloat { destination, .. } => (*destination, [None, None]),
            Instruction::Negate {
                destination,
                source,
            } => (*destination, [Some(*source), None]),
            Instruction::Add {
                destination,
                left,
                right,
            }
            | Instruction::Subtract {
                destination,
                left,
                right,
            }
            | Instruction::Multiply {
                destination,
                left,
                right,
            }
            | Instruction::Divide {
                destination,
                left,
                right,
            }
            | Instruction::Modulo {
                destination,
                left,
                right,
            } => (*destination, [Some(*left), Some(*right)]),
        };
        if destination >= initialized.len()
            || inputs
                .iter()
                .flatten()
                .any(|register| !initialized.get(*register).copied().unwrap_or(false))
        {
            return Err("invalid bytecode register or use before initialization".into());
        }
        initialized[destination] = true;
    }
    if !initialized.get(program.result).copied().unwrap_or(false) {
        return Err("invalid bytecode result register".into());
    }
    drop(memory);
    Ok(())
}
