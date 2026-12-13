//! Safe byte storage, independent of SSA's logical values and no-op drops.

use anvl_runtime::TextSnapshot;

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

enum Storage {
    Bytes {
        bytes: Vec<u8>,
        initialized: Vec<bool>,
    },
    Text(Box<TextSnapshot>),
}

impl Storage {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Bytes { bytes, .. } => bytes,
            Self::Text(text) => text.as_str().as_bytes(),
        }
    }
}

struct Object {
    storage: Storage,
    live: bool,
    permanent: bool,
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
        self.allocate_with(size, alignment, || Storage::Bytes {
            bytes: vec![0; size],
            initialized: vec![false; size],
        })
    }
    fn allocate_with(
        &mut self,
        size: usize,
        alignment: usize,
        storage: impl FnOnce() -> Storage,
    ) -> Result<Pointer, MemoryFault> {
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
            storage: storage(),
            live: true,
            permanent: false,
            box_ordinal: None,
            alignment,
        });
        self.bytes = bytes;
        Ok(Pointer { object, offset: 0 })
    }
    pub fn allocate_text(&mut self, text: String) -> Result<Pointer, MemoryFault> {
        self.allocate_with(text.len(), 1, || {
            Storage::Text(Box::new(TextSnapshot::new(text.into_boxed_str())))
        })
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
    pub fn allocate_static(&mut self, text: &str) -> Result<Pointer, MemoryFault> {
        let pointer = self.allocate_with(text.len(), 1, || {
            Storage::Text(Box::new(TextSnapshot::new(text.into())))
        })?;
        self.objects[pointer.object as usize].permanent = true;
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
        if end > object.storage.bytes().len() {
            return Err(MemoryFault::Bounds);
        }
        Ok(p.offset..end)
    }
    pub fn read(&self, p: Pointer, size: usize, alignment: usize) -> Result<&[u8], MemoryFault> {
        let range = self.range(p, size, alignment)?;
        let storage = &self.objects[p.object as usize].storage;
        if let Storage::Bytes { initialized, .. } = storage
            && !initialized[range.clone()].iter().all(|b| *b)
        {
            return Err(MemoryFault::Uninitialized);
        }
        Ok(&storage.bytes()[range])
    }
    pub fn text_snapshot(
        &self,
        p: Pointer,
        size: usize,
    ) -> Result<Option<&TextSnapshot>, MemoryFault> {
        self.range(p, size, 1)?;
        // A partial range can split a scalar or end before the cached position.
        match &self.objects[p.object as usize].storage {
            Storage::Text(text) if p.offset == 0 && size == text.as_str().len() => Ok(Some(text)),
            _ => Ok(None),
        }
    }
    pub fn write(&mut self, p: Pointer, bytes: &[u8], alignment: usize) -> Result<(), MemoryFault> {
        let range = self.range(p, bytes.len(), alignment)?;
        let Storage::Bytes {
            bytes: target,
            initialized,
        } = &mut self.objects[p.object as usize].storage
        else {
            return Err(MemoryFault::ReadOnly);
        };
        target[range.clone()].copy_from_slice(bytes);
        initialized[range].fill(true);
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
        self.bytes -= object.storage.bytes().len();
        // Preserve the tombstone: stale identities must never name new storage.
        object.storage = Storage::Bytes {
            bytes: Vec::new(),
            initialized: Vec::new(),
        };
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
        let text = memory.allocate_static("abc").unwrap();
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

    #[test]
    fn sealed_text_obeys_byte_limits_and_does_not_outlive_its_object() {
        let mut memory = Memory::new(2, 4);
        let p = memory.allocate_text("éab".into()).unwrap();
        assert_eq!(memory.allocate(1, 1), Err(MemoryFault::ByteLimit));
        assert_eq!(memory.read(p, 4, 1).unwrap(), &[0xc3, 0xa9, b'a', b'b']);
        assert_eq!(memory.write(p, b"x", 1), Err(MemoryFault::ReadOnly));
        assert_eq!(memory.write(p, &[0; 5], 1), Err(MemoryFault::Bounds));
        assert_eq!(memory.normal_exit(), Err(MemoryFault::Leak));
        memory.free(p).unwrap();
        let q = memory.allocate_static("abé").unwrap();
        assert_ne!(p.object, q.object);
        assert_eq!(memory.read(p, 4, 1), Err(MemoryFault::UseAfterFree));
        assert_eq!(memory.free(p), Err(MemoryFault::DoubleFree));
        assert_eq!(memory.allocate(0, 1), Err(MemoryFault::ObjectLimit));
        assert_eq!(memory.normal_exit(), Ok(()));
    }
}
