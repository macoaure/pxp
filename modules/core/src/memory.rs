use std::{any::Any, marker::PhantomData};

struct Slot {
    generation: u64,
    value: Option<Box<dyn Any>>,
}

pub struct MemoryManager {
    slots: Vec<Slot>,
    free: Vec<usize>,
    len: usize,
}

pub struct Handle<T> {
    index: usize,
    generation: u64,
    marker: PhantomData<fn() -> T>,
}

impl<T> Copy for Handle<T> {}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl MemoryManager {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            len: 0,
        }
    }

    pub fn allocate<T: 'static>(&mut self, value: T) -> Handle<T> {
        let (index, generation) = match self.free.pop() {
            Some(index) => {
                let slot = &mut self.slots[index];
                slot.value = Some(Box::new(value));
                (index, slot.generation)
            }
            None => {
                let index = self.slots.len();
                self.slots.push(Slot {
                    generation: 0,
                    value: Some(Box::new(value)),
                });
                (index, 0)
            }
        };

        self.len += 1;
        Handle {
            index,
            generation,
            marker: PhantomData,
        }
    }

    pub fn get<T: 'static>(&self, handle: Handle<T>) -> Option<&T> {
        let slot = self.slots.get(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }

        slot.value.as_ref()?.downcast_ref()
    }

    pub fn release<T: 'static>(&mut self, handle: Handle<T>) -> Option<T> {
        let slot = self.slots.get_mut(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }

        let value = match slot.value.take()?.downcast::<T>() {
            Ok(value) => value,
            Err(value) => {
                slot.value = Some(value);
                return None;
            }
        };

        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(handle.index);
        self.len -= 1;
        Some(*value)
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl Default for MemoryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::MemoryManager;

    #[test]
    fn allocates_and_reads_a_value() {
        let mut memory = MemoryManager::new();
        let handle = memory.allocate(String::from("hello"));

        assert_eq!(memory.get(handle).map(String::as_str), Some("hello"));
    }

    #[test]
    fn releases_a_value_and_invalidates_its_handle() {
        let mut memory = MemoryManager::new();
        let handle = memory.allocate(42_u64);

        assert_eq!(memory.release(handle), Some(42));
        assert_eq!(memory.get(handle), None);
        assert_eq!(memory.len(), 0);
    }
}
