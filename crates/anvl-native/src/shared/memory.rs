//! Safe byte storage, independent of SSA's logical values and no-op drops.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryFault {
    UseAfterFree,
    DoubleFree,
    Uninitialized,
    Bounds,
    Leak,
    Alignment,
    InvalidFree,
    ReadOnly,
    ObjectLimit,
    ByteLimit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Pointer {
    pub object: u32,
    pub offset: usize,
}

struct Object {
    bytes: Vec<u8>,
    initialized: Vec<bool>,
    live: bool,
    permanent: bool,
    read_only: bool,
    box_ordinal: Option<u64>,
    alignment: usize,
}

pub(super) struct Memory {
    objects: Vec<Object>,
    bytes: usize,
    max_objects: usize,
    max_bytes: usize,
}

impl Memory {
    pub fn new(max_objects: usize, max_bytes: usize) -> Self {
        Self {
            objects: Vec::new(),
            bytes: 0,
            max_objects,
            max_bytes,
        }
    }
    pub fn allocate(&mut self, size: usize, alignment: usize) -> Result<Pointer, MemoryFault> {
        if !alignment.is_power_of_two() {
            return Err(MemoryFault::Alignment);
        }
        let bytes = self.bytes.checked_add(size).ok_or(MemoryFault::ByteLimit)?;
        if self.objects.len() >= self.max_objects {
            return Err(MemoryFault::ObjectLimit);
        }
        if bytes > self.max_bytes {
            return Err(MemoryFault::ByteLimit);
        }
        let object = u32::try_from(self.objects.len()).map_err(|_| MemoryFault::ObjectLimit)?;
        self.objects.push(Object {
            bytes: vec![0; size],
            initialized: vec![false; size],
            live: true,
            permanent: false,
            read_only: false,
            box_ordinal: None,
            alignment,
        });
        self.bytes = bytes;
        Ok(Pointer { object, offset: 0 })
    }
    pub fn seal(&mut self, pointer: Pointer) -> Result<(), MemoryFault> {
        self.range(pointer, 0, 1)?;
        self.objects[pointer.object as usize].read_only = true;
        Ok(())
    }
    pub fn allocate_box(
        &mut self,
        size: usize,
        alignment: usize,
        ordinal: u64,
    ) -> Result<Pointer, MemoryFault> {
        let pointer = self.allocate(size, alignment)?;
        self.objects[pointer.object as usize].box_ordinal = Some(ordinal);
        Ok(pointer)
    }
    pub fn box_ordinal(&self, pointer: Pointer) -> Result<u64, MemoryFault> {
        self.range(pointer, 0, 1)?;
        self.objects[pointer.object as usize]
            .box_ordinal
            .ok_or(MemoryFault::Bounds)
    }
    pub fn allocate_static(&mut self, bytes: &[u8]) -> Result<Pointer, MemoryFault> {
        let pointer = self.allocate(bytes.len(), 1)?;
        self.write(pointer, bytes, 1)?;
        self.objects[pointer.object as usize].permanent = true;
        self.objects[pointer.object as usize].read_only = true;
        Ok(pointer)
    }
    pub fn pointer_word(&self, pointer: Pointer) -> Result<u64, MemoryFault> {
        self.range(pointer, 0, 1)?;
        if pointer.offset != 0 {
            return Err(MemoryFault::Bounds);
        }
        Ok(u64::from(pointer.object) + 1)
    }
    pub fn word_pointer(&self, word: u64) -> Result<Pointer, MemoryFault> {
        let object = u32::try_from(word.checked_sub(1).ok_or(MemoryFault::Bounds)?)
            .map_err(|_| MemoryFault::Bounds)?;
        let pointer = Pointer { object, offset: 0 };
        self.range(pointer, 0, 1)?;
        Ok(pointer)
    }
    fn range(
        &self,
        p: Pointer,
        size: usize,
        alignment: usize,
    ) -> Result<std::ops::Range<usize>, MemoryFault> {
        let object = self
            .objects
            .get(p.object as usize)
            .ok_or(MemoryFault::Bounds)?;
        if !object.live {
            return Err(MemoryFault::UseAfterFree);
        }
        if !alignment.is_power_of_two()
            || alignment > object.alignment
            || !p.offset.is_multiple_of(alignment)
        {
            return Err(MemoryFault::Alignment);
        }
        let end = p.offset.checked_add(size).ok_or(MemoryFault::Bounds)?;
        if end > object.bytes.len() {
            return Err(MemoryFault::Bounds);
        }
        Ok(p.offset..end)
    }
    pub fn read(&self, p: Pointer, size: usize, alignment: usize) -> Result<&[u8], MemoryFault> {
        let range = self.range(p, size, alignment)?;
        let object = &self.objects[p.object as usize];
        if !object.initialized[range.clone()].iter().all(|b| *b) {
            return Err(MemoryFault::Uninitialized);
        }
        Ok(&object.bytes[range])
    }
    pub fn write(&mut self, p: Pointer, bytes: &[u8], alignment: usize) -> Result<(), MemoryFault> {
        let range = self.range(p, bytes.len(), alignment)?;
        let object = &mut self.objects[p.object as usize];
        if object.read_only {
            return Err(MemoryFault::ReadOnly);
        }
        object.bytes[range.clone()].copy_from_slice(bytes);
        object.initialized[range].fill(true);
        Ok(())
    }
    pub fn free(&mut self, p: Pointer) -> Result<(), MemoryFault> {
        if p.offset != 0 {
            return Err(MemoryFault::InvalidFree);
        }
        let object = self
            .objects
            .get_mut(p.object as usize)
            .ok_or(MemoryFault::Bounds)?;
        if !object.live {
            return Err(MemoryFault::DoubleFree);
        }
        if object.permanent {
            return Err(MemoryFault::InvalidFree);
        }
        object.live = false;
        self.bytes -= object.bytes.len();
        // Preserve the tombstone: stale identities must never name new storage.
        object.bytes = Vec::new();
        object.initialized = Vec::new();
        Ok(())
    }
    pub fn normal_exit(&self) -> Result<(), MemoryFault> {
        if self.objects.iter().any(|o| o.live && !o.permanent) {
            Err(MemoryFault::Leak)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_oracle_discriminates_all_five_ownership_faults() {
        let mut m = Memory::new(8, 128);
        let p = m.allocate(8, 8).unwrap();
        assert_eq!(m.read(p, 8, 8), Err(MemoryFault::Uninitialized));
        m.write(p, &[3; 8], 8).unwrap();
        assert_eq!(m.read(p, 8, 8).unwrap(), [3; 8]);
        assert_eq!(
            m.read(Pointer { offset: 8, ..p }, 1, 1),
            Err(MemoryFault::Bounds)
        );
        assert_eq!(m.normal_exit(), Err(MemoryFault::Leak));
        m.free(p).unwrap();
        assert_eq!(m.read(p, 1, 1), Err(MemoryFault::UseAfterFree));
        assert_eq!(m.free(p), Err(MemoryFault::DoubleFree));
        m.normal_exit().unwrap();
        let q = m.allocate(8, 8).unwrap();
        assert_ne!(p.object, q.object);
        assert_eq!(m.read(p, 1, 1), Err(MemoryFault::UseAfterFree));
        assert_eq!(
            m.read(Pointer { offset: 1, ..q }, 1, 2),
            Err(MemoryFault::Alignment)
        );
        assert_eq!(m.allocate(129, 1), Err(MemoryFault::ByteLimit));
    }
    #[test]
    fn static_storage_and_zero_size_owning_pointers_have_distinct_contracts() {
        let mut memory = Memory::new(8, 128);
        let text = memory.allocate_static(b"abc").unwrap();
        assert_eq!(memory.read(text, 3, 1).unwrap(), b"abc");
        assert_eq!(memory.free(text), Err(MemoryFault::InvalidFree));
        assert_eq!(memory.write(text, b"z", 1), Err(MemoryFault::ReadOnly));
        assert_eq!(memory.normal_exit(), Ok(()));
        let a = memory.allocate(0, 16).unwrap();
        let b = memory.allocate(0, 16).unwrap();
        let word = memory.pointer_word(a).unwrap();
        assert_ne!(word, memory.pointer_word(b).unwrap());
        assert_eq!(memory.word_pointer(word), Ok(a));
        memory.free(a).unwrap();
        assert_eq!(memory.word_pointer(word), Err(MemoryFault::UseAfterFree));
        memory.free(b).unwrap();
        assert_eq!(memory.normal_exit(), Ok(()));
    }
}
