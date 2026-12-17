use std::{cell::Cell, rc::Rc};

/// Tracks requested live bytes for one request or isolate accounting scope.
/// Clones share counters and the same byte limit.
#[derive(Debug, Clone)]
pub struct MemoryBudget {
    state: Rc<BudgetState>,
}

#[derive(Debug)]
struct BudgetState {
    limit: usize,
    used: Cell<usize>,
    peak: Cell<usize>,
    by_domain: [Cell<usize>; AllocationDomain::COUNT],
    peak_by_domain: [Cell<usize>; AllocationDomain::COUNT],
}

impl MemoryBudget {
    pub fn new(limit: usize) -> Self {
        Self {
            state: Rc::new(BudgetState {
                limit,
                used: Cell::new(0),
                peak: Cell::new(0),
                by_domain: std::array::from_fn(|_| Cell::new(0)),
                peak_by_domain: std::array::from_fn(|_| Cell::new(0)),
            }),
        }
    }

    pub fn used(&self) -> usize {
        self.state.used.get()
    }

    pub fn limit(&self) -> usize {
        self.state.limit
    }

    pub fn reserve(&self, bytes: usize) -> Result<Reservation, MemoryError> {
        self.reserve_in(AllocationDomain::Execution, bytes)
    }

    pub fn reserve_in(
        &self,
        domain: AllocationDomain,
        bytes: usize,
    ) -> Result<Reservation, MemoryError> {
        let next = self
            .state
            .used
            .get()
            .checked_add(bytes)
            .ok_or(MemoryError::LimitExceeded)?;
        if next > self.state.limit {
            return Err(MemoryError::LimitExceeded);
        }
        let domain_index = domain as usize;
        let domain_next = self.state.by_domain[domain_index]
            .get()
            .checked_add(bytes)
            .ok_or(MemoryError::LimitExceeded)?;
        self.state.used.set(next);
        self.state.peak.set(self.state.peak.get().max(next));
        self.state.by_domain[domain_index].set(domain_next);
        self.state.peak_by_domain[domain_index].set(
            self.state.peak_by_domain[domain_index]
                .get()
                .max(domain_next),
        );
        Ok(Reservation {
            state: Rc::clone(&self.state),
            domain,
            bytes,
        })
    }

    pub fn peak(&self) -> usize {
        self.state.peak.get()
    }

    pub fn used_in(&self, domain: AllocationDomain) -> usize {
        self.state.by_domain[domain as usize].get()
    }

    pub fn peak_in(&self, domain: AllocationDomain) -> usize {
        self.state.peak_by_domain[domain as usize].get()
    }
}

/// Releases its accounting when the allocation's lifetime ends.
#[derive(Debug)]
pub struct Reservation {
    state: Rc<BudgetState>,
    domain: AllocationDomain,
    bytes: usize,
}

impl Drop for Reservation {
    fn drop(&mut self) {
        self.state.used.set(self.state.used.get() - self.bytes);
        let domain_used = &self.state.by_domain[self.domain as usize];
        domain_used.set(domain_used.get() - self.bytes);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum AllocationDomain {
    Execution = 0,
    CompilerScratch = 1,
    Bytecode = 2,
    VmFrame = 3,
    IsolateHeap = 4,
    GcWorklist = 5,
    SharedCodeCache = 6,
    RequestTask = 7,
    NativeResource = 8,
}

impl AllocationDomain {
    const COUNT: usize = 9;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    LimitExceeded,
}

impl std::fmt::Display for MemoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("execution memory limit exceeded")
    }
}

impl std::error::Error for MemoryError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reservations_enforce_limit_and_release_on_drop() {
        let budget = MemoryBudget::new(8);
        let reservation = budget.reserve(6).unwrap();
        assert_eq!(budget.used(), 6);
        assert_eq!(budget.reserve(3).unwrap_err(), MemoryError::LimitExceeded);
        drop(reservation);
        assert_eq!(budget.used(), 0);
        assert!(budget.reserve(8).is_ok());
    }

    #[test]
    fn checked_accounting_rejects_overflow() {
        let budget = MemoryBudget::new(usize::MAX);
        let _reservation = budget.reserve(usize::MAX).unwrap();
        assert_eq!(budget.reserve(1).unwrap_err(), MemoryError::LimitExceeded);
    }

    #[test]
    fn tracks_peak_and_live_bytes_by_domain() {
        let budget = MemoryBudget::new(32);
        let lease = budget.reserve_in(AllocationDomain::VmFrame, 12).unwrap();
        assert_eq!(budget.used_in(AllocationDomain::VmFrame), 12);
        drop(lease);
        assert_eq!(budget.used_in(AllocationDomain::VmFrame), 0);
        assert_eq!(budget.peak(), 12);
        assert_eq!(budget.peak_in(AllocationDomain::VmFrame), 12);
    }
}
