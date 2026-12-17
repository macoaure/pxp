//! Stable, isolate-local object storage with explicit strong and weak handles.

use crate::language::memory::{AllocationDomain, MemoryBudget, MemoryError, Reservation};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_HEAP_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Handle {
    heap_id: u64,
    index: usize,
    generation: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeapError {
    InvalidHandle,
    ReferenceCountOverflow,
    MemoryLimitExceeded,
    OutOfMemory,
    IdentityExhausted,
}

impl From<MemoryError> for HeapError {
    fn from(_: MemoryError) -> Self {
        Self::MemoryLimitExceeded
    }
}

struct Node<T> {
    value: T,
    references: usize,
    edges: Vec<Handle>,
    _storage: Reservation,
    edge_storage: Option<Reservation>,
    finalizer: FinalizerState,
    finalizer_queued: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FinalizerState {
    None,
    Pending,
    Running,
    Finalized,
}

/// Non-moving storage. Cloning a `Handle` does not retain it; call `retain` for
/// every new owning slot and `release` when that slot is cleared.
pub struct Heap<T> {
    heap_id: u64,
    budget: MemoryBudget,
    slots: Vec<Slot<T>>,
    free: Vec<usize>,
    candidates: VecDeque<Handle>,
    candidate_limit: usize,
    candidate_overflowed: bool,
    collected: usize,
    _candidate_storage: Reservation,
    deferred: Vec<Handle>,
    finalizer_work: VecDeque<Handle>,
    deferred_storage: Option<Reservation>,
    finalizer_storage: Option<Reservation>,
    pending_finalizers: usize,
}

struct Slot<T> {
    generation: u64,
    node: Option<Node<T>>,
    _storage: Reservation,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollectionStats {
    pub examined: usize,
    pub reclaimed: usize,
    pub pending_candidates: usize,
    pub pending_finalizers: usize,
    pub candidate_overflowed: bool,
    pub deferred: bool,
}

impl<T> Heap<T> {
    pub fn new(budget: MemoryBudget, candidate_limit: usize) -> Result<Self, HeapError> {
        let candidate_bytes = candidate_limit
            .checked_mul(std::mem::size_of::<Handle>())
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let candidate_storage = budget.reserve_in(AllocationDomain::GcWorklist, candidate_bytes)?;
        let mut candidates = VecDeque::new();
        candidates
            .try_reserve_exact(candidate_limit)
            .map_err(|_| HeapError::OutOfMemory)?;
        let heap_id = NEXT_HEAP_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| HeapError::IdentityExhausted)?;
        Ok(Self {
            heap_id,
            budget,
            slots: Vec::new(),
            free: Vec::new(),
            candidates,
            candidate_limit,
            candidate_overflowed: false,
            collected: 0,
            _candidate_storage: candidate_storage,
            deferred: Vec::new(),
            finalizer_work: VecDeque::new(),
            deferred_storage: None,
            finalizer_storage: None,
            pending_finalizers: 0,
        })
    }

    pub fn allocate(&mut self, value: T) -> Result<Handle, HeapError> {
        self.allocate_with_bytes(value, 0)
    }

    /// Allocates a payload while charging its caller-measured dynamic storage.
    /// `extra_bytes` covers allocations owned by `value` beyond its inline size.
    pub fn allocate_with_bytes(
        &mut self,
        value: T,
        extra_bytes: usize,
    ) -> Result<Handle, HeapError> {
        self.allocate_node(value, extra_bytes, FinalizerState::None)
    }

    pub fn allocate_with_finalizer(
        &mut self,
        value: T,
        extra_bytes: usize,
    ) -> Result<Handle, HeapError> {
        self.allocate_node(value, extra_bytes, FinalizerState::Pending)
    }

    fn allocate_node(
        &mut self,
        value: T,
        extra_bytes: usize,
        finalizer: FinalizerState,
    ) -> Result<Handle, HeapError> {
        let bytes = std::mem::size_of::<Node<T>>()
            .checked_add(extra_bytes)
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let storage = self
            .budget
            .reserve_in(AllocationDomain::IsolateHeap, bytes)?;
        let node = Node {
            value,
            references: 1,
            edges: Vec::new(),
            _storage: storage,
            edge_storage: None,
            finalizer,
            finalizer_queued: false,
        };
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index];
            slot.node = Some(node);
            Ok(Handle {
                heap_id: self.heap_id,
                index,
                generation: slot.generation,
            })
        } else {
            let index = self.slots.len();
            let slot_bytes = std::mem::size_of::<Slot<T>>()
                .checked_add(std::mem::size_of::<usize>())
                .ok_or(HeapError::MemoryLimitExceeded)?;
            let slot_storage = self
                .budget
                .reserve_in(AllocationDomain::IsolateHeap, slot_bytes)?;
            self.slots
                .try_reserve_exact(1)
                .map_err(|_| HeapError::OutOfMemory)?;
            let free_capacity = self
                .slots
                .len()
                .checked_add(1)
                .ok_or(HeapError::MemoryLimitExceeded)?;
            self.free
                .try_reserve_exact(free_capacity.saturating_sub(self.free.len()))
                .map_err(|_| HeapError::OutOfMemory)?;
            self.slots.push(Slot {
                generation: 0,
                node: Some(node),
                _storage: slot_storage,
            });
            Ok(Handle {
                heap_id: self.heap_id,
                index,
                generation: 0,
            })
        }
    }

    pub fn get(&self, handle: Handle) -> Result<&T, HeapError> {
        self.node(handle).map(|node| &node.value)
    }

    pub fn retain(&mut self, handle: Handle) -> Result<(), HeapError> {
        let node = self.node_mut(handle)?;
        node.references = node
            .references
            .checked_add(1)
            .ok_or(HeapError::ReferenceCountOverflow)?;
        Ok(())
    }

    pub fn release(&mut self, handle: Handle) -> Result<(), HeapError> {
        if self.deferred.contains(&handle) {
            let node = self.node_mut(handle)?;
            node.references = node
                .references
                .checked_sub(1)
                .ok_or(HeapError::InvalidHandle)?;
            self.note_candidate(handle);
            return Ok(());
        }
        let current = self.node(handle)?;
        if current.references == 1 && current.finalizer == FinalizerState::Pending {
            self.node_mut(handle)?.references = 0;
            self.note_candidate(handle);
            return Ok(());
        }
        if current.references == 1 {
            let edges = self.live_edge_count()?;
            let capacity = edges.checked_add(1).ok_or(HeapError::MemoryLimitExceeded)?;
            let bytes = capacity
                .checked_mul(std::mem::size_of::<Handle>())
                .ok_or(HeapError::MemoryLimitExceeded)?;
            let _scratch = self
                .budget
                .reserve_in(AllocationDomain::GcWorklist, bytes)?;
            let mut work = Vec::new();
            work.try_reserve_exact(capacity)
                .map_err(|_| HeapError::OutOfMemory)?;
            work.push(handle);
            self.node_mut(handle)?.references = 0;
            self.reclaim_zeroes(work);
            return Ok(());
        }
        let remaining = {
            let node = self.node_mut(handle)?;
            node.references = node
                .references
                .checked_sub(1)
                .ok_or(HeapError::InvalidHandle)?;
            node.references
        };
        debug_assert!(remaining > 0);
        self.note_candidate(handle);
        Ok(())
    }

    /// Replaces all outgoing strong edges, retaining new edges before releasing old ones.
    pub fn set_edges(&mut self, from: Handle, edges: &[Handle]) -> Result<(), HeapError> {
        self.node(from)?;
        let edge_bytes = edges
            .len()
            .checked_mul(std::mem::size_of::<Handle>())
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let edge_storage = self
            .budget
            .reserve_in(AllocationDomain::IsolateHeap, edge_bytes)?;
        let mut new_edges = Vec::new();
        new_edges
            .try_reserve_exact(edges.len())
            .map_err(|_| HeapError::OutOfMemory)?;
        new_edges.extend_from_slice(edges);
        let old_edge_count = self.node(from)?.edges.len();
        let work_capacity = self
            .live_edge_count()?
            .checked_add(edges.len())
            .and_then(|count| count.checked_add(old_edge_count))
            .and_then(|count| count.checked_add(1))
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let work_bytes = work_capacity
            .checked_mul(std::mem::size_of::<Handle>())
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let _scratch = self
            .budget
            .reserve_in(AllocationDomain::GcWorklist, work_bytes)?;
        let mut work = Vec::new();
        work.try_reserve_exact(work_capacity)
            .map_err(|_| HeapError::OutOfMemory)?;
        for (retained, edge) in edges.iter().enumerate() {
            if let Err(error) = self.retain(*edge) {
                for acquired in &edges[..retained] {
                    self.node_mut(*acquired)
                        .expect("retained edge stays valid")
                        .references -= 1;
                }
                return Err(error);
            }
        }
        let node = self.node_mut(from)?;
        let old = std::mem::replace(&mut node.edges, new_edges);
        node.edge_storage = Some(edge_storage);
        for edge in old {
            self.release_with_worklist(edge, &mut work)?;
        }
        Ok(())
    }

    pub fn downgrade(&self, handle: Handle) -> Result<WeakHandle, HeapError> {
        self.node(handle)?;
        Ok(WeakHandle(handle))
    }

    pub fn upgrade(&mut self, weak: WeakHandle) -> Result<Option<Handle>, HeapError> {
        match self.node(weak.0) {
            Ok(_) => {
                self.retain(weak.0)?;
                Ok(Some(weak.0))
            }
            Err(_) => Ok(None),
        }
    }

    /// Trial-deletes the bounded candidate closure. Call only at an executor safe point;
    /// finalizer work is returned to the caller and no user callback runs here.
    pub fn collect_cycles(&mut self) -> Result<CollectionStats, HeapError> {
        if !self.deferred.is_empty() {
            return Ok(CollectionStats {
                deferred: true,
                pending_candidates: self.candidates.len(),
                pending_finalizers: self.pending_finalizers,
                ..CollectionStats::default()
            });
        }
        let slots = self.slots.len();
        let edges = self
            .slots
            .iter()
            .filter_map(|slot| slot.node.as_ref())
            .try_fold(0usize, |total, node| total.checked_add(node.edges.len()))
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let seed_count = if self.candidate_overflowed {
            slots
        } else {
            self.candidates.len()
        };
        let work_capacity = seed_count
            .max(slots)
            .checked_add(edges)
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let scratch_bytes = slots
            .checked_mul(
                std::mem::size_of::<usize>()
                    + 2 * std::mem::size_of::<bool>()
                    + 2 * std::mem::size_of::<Handle>(),
            )
            .and_then(|bytes| {
                bytes.checked_add(work_capacity.checked_mul(std::mem::size_of::<Handle>())?)
            })
            .and_then(|bytes| bytes.checked_add(edges.checked_mul(std::mem::size_of::<Handle>())?))
            .ok_or(HeapError::MemoryLimitExceeded)?;
        let _scratch = self
            .budget
            .reserve_in(AllocationDomain::GcWorklist, scratch_bytes)?;

        let mut members = Vec::new();
        let mut seen = Vec::new();
        let mut trial = Vec::new();
        let mut live = Vec::new();
        let mut work = Vec::new();
        let mut dead = Vec::new();
        members
            .try_reserve_exact(slots)
            .map_err(|_| HeapError::OutOfMemory)?;
        seen.try_reserve_exact(slots)
            .map_err(|_| HeapError::OutOfMemory)?;
        trial
            .try_reserve_exact(slots)
            .map_err(|_| HeapError::OutOfMemory)?;
        live.try_reserve_exact(slots)
            .map_err(|_| HeapError::OutOfMemory)?;
        work.try_reserve_exact(work_capacity)
            .map_err(|_| HeapError::OutOfMemory)?;
        dead.try_reserve_exact(slots)
            .map_err(|_| HeapError::OutOfMemory)?;
        seen.resize(slots, false);
        trial.resize(slots, 0usize);
        live.resize(slots, false);

        let full_scan = self.candidate_overflowed;
        if full_scan {
            for (index, slot) in self.slots.iter().enumerate() {
                if slot.node.is_some() {
                    work.push(Handle {
                        heap_id: self.heap_id,
                        index,
                        generation: slot.generation,
                    });
                }
            }
        } else {
            work.extend(self.candidates.iter().copied());
        }
        while let Some(handle) = work.pop() {
            if !self.valid(handle) || seen[handle.index] {
                continue;
            }
            seen[handle.index] = true;
            members.push(handle);
            if let Ok(node) = self.node(handle) {
                work.extend(node.edges.iter().copied());
            }
        }
        for handle in &members {
            trial[handle.index] = self.node(*handle).unwrap().references;
        }
        for handle in &members {
            for edge in &self.node(*handle).unwrap().edges {
                if self.valid(*edge) && seen[edge.index] {
                    trial[edge.index] = trial[edge.index]
                        .checked_sub(1)
                        .ok_or(HeapError::InvalidHandle)?;
                }
            }
        }
        for handle in members.iter().copied().filter(|h| trial[h.index] > 0) {
            work.push(handle);
        }
        while let Some(handle) = work.pop() {
            if live[handle.index] {
                continue;
            }
            live[handle.index] = true;
            if let Ok(node) = self.node(handle) {
                work.extend(node.edges.iter().copied().filter(|edge| self.valid(*edge)));
            }
        }
        dead.extend(members.iter().copied().filter(|h| !live[h.index]));
        let reclaimed = dead.len();
        let finalizer_count = dead
            .iter()
            .filter(|h| {
                self.node(**h)
                    .is_ok_and(|n| n.finalizer == FinalizerState::Pending)
            })
            .count();
        if finalizer_count > 0 {
            let deferred_bytes = reclaimed
                .checked_mul(std::mem::size_of::<Handle>())
                .ok_or(HeapError::MemoryLimitExceeded)?;
            let finalizer_bytes = finalizer_count
                .checked_mul(std::mem::size_of::<Handle>())
                .ok_or(HeapError::MemoryLimitExceeded)?;
            let deferred_storage = self
                .budget
                .reserve_in(AllocationDomain::GcWorklist, deferred_bytes)?;
            let finalizer_storage = self
                .budget
                .reserve_in(AllocationDomain::GcWorklist, finalizer_bytes)?;
            let mut deferred = Vec::new();
            let mut finalizer_work = VecDeque::new();
            deferred
                .try_reserve_exact(reclaimed)
                .map_err(|_| HeapError::OutOfMemory)?;
            finalizer_work
                .try_reserve_exact(finalizer_count)
                .map_err(|_| HeapError::OutOfMemory)?;
            for handle in &dead {
                deferred.push(*handle);
                let node = self.node_mut(*handle)?;
                if node.finalizer == FinalizerState::Pending {
                    node.finalizer_queued = true;
                    finalizer_work.push_back(*handle);
                }
            }
            self.deferred = deferred;
            self.finalizer_work = finalizer_work;
            self.deferred_storage = Some(deferred_storage);
            self.finalizer_storage = Some(finalizer_storage);
            self.pending_finalizers = finalizer_count;
            self.candidates.clear();
            self.candidate_overflowed = false;
            return Ok(CollectionStats {
                examined: members.len(),
                deferred: true,
                pending_candidates: self.candidates.len(),
                pending_finalizers: finalizer_count,
                candidate_overflowed: full_scan,
                ..CollectionStats::default()
            });
        }
        self.candidates.clear();
        self.candidate_overflowed = false;
        work.clear();
        for handle in dead {
            if let Some(node) = self.take_node(handle) {
                work.extend(node.edges);
            }
        }
        let mut cursor = 0;
        while cursor < work.len() {
            let edge = work[cursor];
            cursor += 1;
            if let Ok(node) = self.node_mut(edge) {
                node.references = node
                    .references
                    .checked_sub(1)
                    .expect("dead edge owns a strong reference");
                if node.references == 0 {
                    if let Some(node) = self.take_node(edge) {
                        work.extend(node.edges);
                    }
                } else {
                    self.note_candidate(edge);
                }
            }
        }
        self.collected = self.collected.saturating_add(reclaimed);
        Ok(CollectionStats {
            examined: members.len(),
            reclaimed,
            pending_candidates: self.candidates.len(),
            pending_finalizers: 0,
            candidate_overflowed: full_scan,
            deferred: false,
        })
    }

    pub fn collected(&self) -> usize {
        self.collected
    }

    pub(crate) fn heap_id(&self) -> u64 {
        self.heap_id
    }

    pub(crate) fn budget(&self) -> &MemoryBudget {
        &self.budget
    }

    pub fn root_stack(&self) -> super::RootStack {
        super::RootStack::new(self)
    }

    /// Returns the next deferred finalizer and marks it running before user code executes.
    pub fn take_finalizer_work(&mut self) -> Option<Handle> {
        let handle = self.finalizer_work.pop_front()?;
        let node = self.node_mut(handle).ok()?;
        if node.finalizer != FinalizerState::Pending || !node.finalizer_queued {
            return None;
        }
        node.finalizer = FinalizerState::Running;
        Some(handle)
    }

    /// Completes a finalizer after the executor returns, including when user code failed.
    /// Once the batch finishes, trial deletion runs again so resurrected nodes stay live.
    pub fn complete_finalizer(&mut self, handle: Handle) -> Result<CollectionStats, HeapError> {
        let node = self.node_mut(handle)?;
        if node.finalizer != FinalizerState::Running {
            return Err(HeapError::InvalidHandle);
        }
        node.finalizer = FinalizerState::Finalized;
        self.pending_finalizers = self
            .pending_finalizers
            .checked_sub(1)
            .ok_or(HeapError::InvalidHandle)?;
        if self.pending_finalizers > 0 {
            return Ok(CollectionStats {
                deferred: true,
                pending_candidates: self.candidates.len(),
                pending_finalizers: self.pending_finalizers,
                ..CollectionStats::default()
            });
        }
        self.deferred.clear();
        self.deferred_storage = None;
        self.finalizer_storage = None;
        self.candidate_overflowed = true;
        self.collect_cycles()
    }

    fn note_candidate(&mut self, handle: Handle) {
        if self.candidate_limit == 0 || self.candidates.len() >= self.candidate_limit {
            self.candidate_overflowed = true;
            return;
        }
        if !self.candidates.contains(&handle) {
            self.candidates.push_back(handle);
        }
    }

    fn reclaim_zeroes(&mut self, mut work: Vec<Handle>) {
        while let Some(handle) = work.pop() {
            if !self.valid(handle) || self.node(handle).map_or(true, |n| n.references != 0) {
                continue;
            }
            let Some(node) = self.take_node(handle) else {
                continue;
            };
            self.collected += 1;
            for edge in node.edges {
                if let Ok(node) = self.node_mut(edge) {
                    node.references = node.references.saturating_sub(1);
                    if node.references == 0 {
                        work.push(edge);
                    } else {
                        self.note_candidate(edge);
                    }
                }
            }
        }
    }

    fn release_with_worklist(
        &mut self,
        handle: Handle,
        work: &mut Vec<Handle>,
    ) -> Result<(), HeapError> {
        let remaining = self
            .node_mut(handle)?
            .references
            .checked_sub(1)
            .ok_or(HeapError::InvalidHandle)?;
        self.node_mut(handle)?.references = remaining;
        if remaining == 0 {
            work.push(handle);
            while let Some(current) = work.pop() {
                let Some(node) = self.node(current).ok().filter(|node| node.references == 0) else {
                    continue;
                };
                let edges = node.edges.len();
                let reclaimed = self.take_node(current).expect("validated node");
                self.collected = self.collected.saturating_add(1);
                debug_assert!(reclaimed.edges.len() <= edges);
                for edge in reclaimed.edges {
                    if let Ok(target) = self.node_mut(edge) {
                        target.references = target
                            .references
                            .checked_sub(1)
                            .expect("edge owns a strong reference");
                        if target.references == 0 {
                            work.push(edge);
                        } else {
                            self.note_candidate(edge);
                        }
                    }
                }
            }
        } else {
            self.note_candidate(handle);
        }
        Ok(())
    }

    fn valid(&self, handle: Handle) -> bool {
        self.node(handle).is_ok()
    }
    fn live_edge_count(&self) -> Result<usize, HeapError> {
        self.slots
            .iter()
            .filter_map(|slot| slot.node.as_ref())
            .try_fold(0usize, |sum, node| {
                sum.checked_add(node.edges.len())
                    .ok_or(HeapError::MemoryLimitExceeded)
            })
    }
    fn node(&self, handle: Handle) -> Result<&Node<T>, HeapError> {
        if handle.heap_id != self.heap_id {
            return Err(HeapError::InvalidHandle);
        }
        self.slots
            .get(handle.index)
            .filter(|s| s.generation == handle.generation)
            .and_then(|s| s.node.as_ref())
            .ok_or(HeapError::InvalidHandle)
    }
    fn node_mut(&mut self, handle: Handle) -> Result<&mut Node<T>, HeapError> {
        self.slots
            .get_mut(handle.index)
            .filter(|s| s.generation == handle.generation)
            .and_then(|s| s.node.as_mut())
            .ok_or(HeapError::InvalidHandle)
    }
    fn take_node(&mut self, handle: Handle) -> Option<Node<T>> {
        if let Some(slot) = self
            .slots
            .get_mut(handle.index)
            .filter(|s| s.generation == handle.generation)
        {
            let node = slot.node.take()?;
            if let Some(generation) = slot.generation.checked_add(1) {
                slot.generation = generation;
                self.free.push(handle.index);
            }
            return Some(node);
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeakHandle(Handle);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_collection_releases_edges_to_surviving_nodes() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::new(budget, 8).unwrap();
        let a = heap.allocate("a").unwrap();
        let b = heap.allocate("b").unwrap();
        let live = heap.allocate("live").unwrap();
        heap.set_edges(a, &[b]).unwrap();
        heap.set_edges(b, &[a, live]).unwrap();
        heap.release(a).unwrap();
        heap.release(b).unwrap();

        let stats = heap.collect_cycles().unwrap();
        assert_eq!(stats.reclaimed, 2);
        assert_eq!(heap.get(live), Ok(&"live"));
        heap.release(live).unwrap();
        assert_eq!(heap.get(live), Err(HeapError::InvalidHandle));
    }

    #[test]
    fn edge_replacement_rolls_back_retains_on_invalid_handle() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::new(budget, 8).unwrap();
        let from = heap.allocate(0).unwrap();
        let target = heap.allocate(1).unwrap();
        let stale = Handle {
            heap_id: heap.heap_id,
            index: usize::MAX,
            generation: 0,
        };
        assert_eq!(
            heap.set_edges(from, &[target, stale]),
            Err(HeapError::InvalidHandle)
        );
        heap.release(target).unwrap();
        assert_eq!(heap.get(target), Err(HeapError::InvalidHandle));
        assert!(heap.get(from).is_ok());
    }

    #[test]
    fn edge_replacement_budget_failure_keeps_old_edges_and_new_owners() {
        let budget = MemoryBudget::new(8192);
        let mut heap = Heap::new(budget.clone(), 8).unwrap();
        let from = heap.allocate(0).unwrap();
        let old = heap.allocate(1).unwrap();
        let new = heap.allocate(2).unwrap();
        heap.set_edges(from, &[old]).unwrap();
        let remaining = budget.limit() - budget.used();
        let _hold = budget
            .reserve(remaining - std::mem::size_of::<Handle>())
            .unwrap();

        assert_eq!(
            heap.set_edges(from, &[new]),
            Err(HeapError::MemoryLimitExceeded)
        );
        drop(_hold);
        heap.release(new).unwrap();
        assert_eq!(heap.get(new), Err(HeapError::InvalidHandle));
        heap.release(old).unwrap();
        assert!(heap.get(old).is_ok());
        heap.release(from).unwrap();
        assert_eq!(heap.get(old), Err(HeapError::InvalidHandle));
    }

    #[test]
    fn candidate_overflow_falls_back_to_full_scan_including_zero_limit() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::new(budget, 0).unwrap();
        let a = heap.allocate(1).unwrap();
        let b = heap.allocate(2).unwrap();
        heap.set_edges(a, &[b]).unwrap();
        heap.set_edges(b, &[a]).unwrap();
        heap.release(a).unwrap();
        heap.release(b).unwrap();
        let stats = heap.collect_cycles().unwrap();
        assert!(stats.candidate_overflowed);
        assert_eq!(stats.reclaimed, 2);
    }

    #[test]
    fn failed_collection_reservation_leaves_graph_and_candidates_unchanged() {
        let budget = MemoryBudget::new(4096);
        let mut heap = Heap::new(budget.clone(), 8).unwrap();
        let a = heap.allocate(1).unwrap();
        let b = heap.allocate(2).unwrap();
        heap.set_edges(a, &[b]).unwrap();
        heap.set_edges(b, &[a]).unwrap();
        heap.release(a).unwrap();
        heap.release(b).unwrap();
        let remaining = budget.limit() - budget.used();
        let _exhaust = budget.reserve(remaining).unwrap();

        assert_eq!(heap.collect_cycles(), Err(HeapError::MemoryLimitExceeded));
        assert!(heap.get(a).is_ok());
        assert!(heap.get(b).is_ok());
    }

    #[test]
    fn failed_last_release_reservation_keeps_owner_alive() {
        let budget = MemoryBudget::new(4096);
        let mut heap = Heap::new(budget.clone(), 8).unwrap();
        let value = heap.allocate(7).unwrap();
        let remaining = budget.limit() - budget.used();
        let _exhaust = budget.reserve(remaining).unwrap();

        assert_eq!(heap.release(value), Err(HeapError::MemoryLimitExceeded));
        assert_eq!(heap.get(value), Ok(&7));
    }

    #[test]
    fn finalizer_is_queued_once_and_can_resurrect_its_node() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::new(budget, 16).unwrap();
        let value = heap.allocate_with_finalizer("resurrect", 0).unwrap();
        heap.release(value).unwrap();
        assert!(heap.collect_cycles().unwrap().deferred);
        assert_eq!(heap.take_finalizer_work(), Some(value));
        heap.retain(value).unwrap();
        assert_eq!(heap.take_finalizer_work(), None);
        let completed = heap.complete_finalizer(value).unwrap();
        assert_eq!(completed.reclaimed, 0);
        assert_eq!(heap.get(value), Ok(&"resurrect"));
        assert_eq!(heap.take_finalizer_work(), None);
        heap.release(value).unwrap();
        assert_eq!(heap.get(value), Err(HeapError::InvalidHandle));
    }

    #[test]
    fn finalizable_cycle_waits_for_work_then_reclaims_without_rerunning() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::new(budget, 16).unwrap();
        let a = heap.allocate_with_finalizer("a", 0).unwrap();
        let b = heap.allocate("b").unwrap();
        heap.set_edges(a, &[b]).unwrap();
        heap.set_edges(b, &[a]).unwrap();
        heap.release(a).unwrap();
        heap.release(b).unwrap();

        assert_eq!(heap.collect_cycles().unwrap().reclaimed, 0);
        assert!(heap.collect_cycles().unwrap().deferred);
        assert_eq!(heap.take_finalizer_work(), Some(a));
        let stats = heap.complete_finalizer(a).unwrap();
        assert_eq!(stats.reclaimed, 2);
        assert_eq!(heap.take_finalizer_work(), None);
        assert_eq!(heap.collect_cycles().unwrap().reclaimed, 0);
    }

    #[test]
    fn collection_is_deferred_while_finalizer_work_is_running() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::new(budget, 16).unwrap();
        let value = heap.allocate_with_finalizer(42, 0).unwrap();
        heap.release(value).unwrap();
        heap.collect_cycles().unwrap();
        heap.take_finalizer_work().unwrap();
        let nested = heap.collect_cycles().unwrap();
        assert!(nested.deferred);
        assert!(heap.get(value).is_ok());
    }

    #[test]
    fn handles_are_isolate_local() {
        let mut first = Heap::new(MemoryBudget::new(100_000), 4).unwrap();
        let mut second = Heap::<i32>::new(MemoryBudget::new(100_000), 4).unwrap();
        let foreign = first.allocate(1).unwrap();
        second.allocate(2).unwrap();
        assert_eq!(second.get(foreign), Err(HeapError::InvalidHandle));
        assert_eq!(second.upgrade(WeakHandle(foreign)), Ok(None));
    }

    #[test]
    fn weak_handles_do_not_keep_nodes_alive() {
        let mut heap = Heap::new(MemoryBudget::new(100_000), 4).unwrap();
        let value = heap.allocate(7).unwrap();
        let weak = heap.downgrade(value).unwrap();
        heap.release(value).unwrap();
        assert_eq!(heap.upgrade(weak), Ok(None));
    }

    #[test]
    fn root_stack_protects_handles_until_explicit_cleanup() {
        let budget = MemoryBudget::new(100_000);
        let mut heap = Heap::new(budget.clone(), 4).unwrap();
        let value = heap.allocate(7).unwrap();
        let mut roots = heap.root_stack();
        roots.push(&mut heap, value).unwrap();
        heap.release(value).unwrap();

        assert_eq!(heap.collect_cycles().unwrap().reclaimed, 0);
        assert_eq!(heap.get(value), Ok(&7));
        assert!(budget.used_in(AllocationDomain::VmFrame) > 0);

        roots.clear(&mut heap).unwrap();
        assert!(roots.is_empty());
        assert!(budget.used_in(AllocationDomain::VmFrame) > 0);
        assert_eq!(heap.get(value), Err(HeapError::InvalidHandle));
        drop(roots);
        assert_eq!(budget.used_in(AllocationDomain::VmFrame), 0);
    }

    #[test]
    fn root_stack_rejects_handles_from_another_heap() {
        let mut first = Heap::new(MemoryBudget::new(100_000), 4).unwrap();
        let second = Heap::<i32>::new(MemoryBudget::new(100_000), 4).unwrap();
        let handle = first.allocate(1).unwrap();
        let mut roots = second.root_stack();
        assert_eq!(
            roots.push(&mut first, handle),
            Err(HeapError::InvalidHandle)
        );
    }

    #[test]
    fn root_stack_replaces_owning_slots_transactionally() {
        let mut heap = Heap::new(MemoryBudget::new(100_000), 4).unwrap();
        let old = heap.allocate(1).unwrap();
        let new = heap.allocate(2).unwrap();
        let mut roots = heap.root_stack();
        roots.push(&mut heap, old).unwrap();
        roots.replace(&mut heap, 0, new).unwrap();
        heap.release(old).unwrap();
        heap.release(new).unwrap();

        assert_eq!(heap.get(old), Err(HeapError::InvalidHandle));
        assert_eq!(heap.get(new), Ok(&2));
        roots.clear(&mut heap).unwrap();
        assert_eq!(heap.get(new), Err(HeapError::InvalidHandle));
    }

    #[test]
    fn exhausted_generation_slots_are_retired_instead_of_wrapping() {
        let budget = MemoryBudget::new(1_000_000);
        let mut heap = Heap::<u8>::new(budget, 2).unwrap();
        let original = heap.allocate(1).unwrap();
        heap.slots[original.index].generation = u64::MAX;
        let last = Handle {
            heap_id: heap.heap_id,
            index: original.index,
            generation: u64::MAX,
        };
        heap.release(last).unwrap();
        let next = heap.allocate(2).unwrap();
        assert_ne!(next.index, last.index);
        assert_eq!(heap.get(last), Err(HeapError::InvalidHandle));
    }
}
