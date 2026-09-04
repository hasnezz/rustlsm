use crate::memtable::Memtable;

pub struct Engine<M: Memtable> {
    memtable: M,
}

impl<M: Memtable> Engine<M> {
    pub fn new(memtable: M) -> Self {
        Self { memtable }
    }
}
