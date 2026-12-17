use super::super::{
    bytecode::{Instruction, Program},
    numeric,
    values::Value,
};
use crate::language::memory::{AllocationDomain, MemoryBudget};

pub(super) fn run(program: &Program, budget: &MemoryBudget) -> Result<Value, String> {
    let bytes = program
        .register_count
        .checked_mul(std::mem::size_of::<Option<Value>>())
        .ok_or_else(|| "execution memory limit exceeded".to_owned())?;
    let _memory = budget
        .reserve_in(AllocationDomain::VmFrame, bytes)
        .map_err(|error| error.to_string())?;
    let mut registers = Vec::new();
    registers
        .try_reserve_exact(program.register_count)
        .map_err(|_| "unable to allocate VM frame".to_owned())?;
    registers.resize(program.register_count, None);
    for instruction in &program.instructions {
        let value = match *instruction {
            Instruction::LoadInteger { value, .. } => Value::Integer(value),
            Instruction::LoadFloat { value, .. } => {
                if value.is_finite() {
                    Value::Float(value)
                } else {
                    return Err("non-finite float".into());
                }
            }
            Instruction::Negate { source, .. } => numeric::negate(read(&registers, source)?)?,
            Instruction::Add { left, right, .. } => {
                numeric::add(read(&registers, left)?, read(&registers, right)?)?
            }
            Instruction::Subtract { left, right, .. } => {
                numeric::subtract(read(&registers, left)?, read(&registers, right)?)?
            }
            Instruction::Multiply { left, right, .. } => {
                numeric::multiply(read(&registers, left)?, read(&registers, right)?)?
            }
            Instruction::Divide { left, right, .. } => {
                numeric::divide(read(&registers, left)?, read(&registers, right)?)?
            }
            Instruction::Modulo { left, right, .. } => {
                numeric::modulo(read(&registers, left)?, read(&registers, right)?)?
            }
        };
        let destination = match *instruction {
            Instruction::LoadInteger { destination, .. }
            | Instruction::LoadFloat { destination, .. }
            | Instruction::Negate { destination, .. }
            | Instruction::Add { destination, .. }
            | Instruction::Subtract { destination, .. }
            | Instruction::Multiply { destination, .. }
            | Instruction::Divide { destination, .. }
            | Instruction::Modulo { destination, .. } => destination,
        };
        registers[destination] = Some(value);
    }
    read(&registers, program.result)
}

fn read(registers: &[Option<Value>], index: usize) -> Result<Value, String> {
    registers
        .get(index)
        .cloned()
        .flatten()
        .ok_or_else(|| "invalid bytecode register".into())
}
