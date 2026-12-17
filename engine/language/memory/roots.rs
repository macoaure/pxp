//! Explicit roots for VM frames, suspended tasks, and temporary safepoints.

use super::{AllocationDomain, Handle, Heap, HeapError, MemoryBudget, Reservation};

/// A manually cleaned stack of strong roots for one heap.
///
/// Call [`RootStack::clear`] before dropping the stack. Dropping it releases the
/// accounting reservations, but deliberately does not silently release handles.
#[must_use = "clear roots before dropping the stack"]
pub struct RootStack {
    heap_id: u64,
    budget: MemoryBudget,
    entries: Vec<RootEntry>,
    len: usize,
}

struct RootEntry {
    handle: Option<Handle>,
    _storage: Reservation,
}

impl RootStack {
    pub(crate) fn new<T>(heap: &Heap<T>) -> Self {
        Self {
            heap_id: heap.heap_id(),
            budget: heap.budget().clone(),
            entries: Vec::new(),
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push<T>(&mut self, heap: &mut Heap<T>, handle: Handle) -> Result<(), HeapError> {
        if self.heap_id != heap.heap_id() {
            return Err(HeapError::InvalidHandle);
        }
        let storage = if self.len == self.entries.len() {
            Some(
                self.budget
                    .reserve_in(AllocationDomain::VmFrame, std::mem::size_of::<RootEntry>())?,
            )
        } else {
            None
        };
        heap.retain(handle)?;
        if let Some(storage) = storage {
            if self.entries.try_reserve_exact(1).is_err() {
                heap.release(handle)
                    .expect("the retained root must be releasable");
                return Err(HeapError::OutOfMemory);
            }
            self.entries.push(RootEntry {
                handle: Some(handle),
                _storage: storage,
            });
        } else {
            self.entries[self.len].handle = Some(handle);
        }
        self.len += 1;
        Ok(())
    }

    pub fn pop<T>(&mut self, heap: &mut Heap<T>) -> Result<Option<Handle>, HeapError> {
        if self.heap_id != heap.heap_id() {
            return Err(HeapError::InvalidHandle);
        }
        if self.len == 0 {
            return Ok(None);
        }
        let entry = &self.entries[self.len - 1];
        let handle = entry.handle.expect("live root entry has a handle");
        heap.release(handle)?;
        self.entries[self.len - 1].handle = None;
        self.len -= 1;
        Ok(Some(handle))
    }

    /// Replaces one owning frame slot, retaining the new value before releasing the old one.
    pub fn replace<T>(
        &mut self,
        heap: &mut Heap<T>,
        index: usize,
        handle: Handle,
    ) -> Result<(), HeapError> {
        if self.heap_id != heap.heap_id() {
            return Err(HeapError::InvalidHandle);
        }
        let old = self
            .entries
            .get(index)
            .filter(|_| index < self.len)
            .and_then(|entry| entry.handle)
            .ok_or(HeapError::InvalidHandle)?;
        if old == handle {
            return Ok(());
        }
        heap.retain(handle)?;
        if let Err(error) = heap.release(old) {
            heap.release(handle)
                .expect("the retained replacement must be releasable");
            return Err(error);
        }
        self.entries[index].handle = Some(handle);
        Ok(())
    }

    /// Releases roots in reverse order. If release cannot reserve cleanup memory,
    /// the current and remaining roots stay on the stack for a later retry.
    pub fn clear<T>(&mut self, heap: &mut Heap<T>) -> Result<(), HeapError> {
        while self.pop(heap)?.is_some() {}
        Ok(())
    }
}
