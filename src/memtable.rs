#[derive(Debug, PartialEq, PartialOrd)]
pub struct StorageKey(pub Vec<u8>);

#[allow(dead_code)]
#[derive(Debug)]
pub struct StorageLocation {
    blob_id: u32,
    offset: u64,
    length: u64,
}

#[allow(dead_code)]
pub trait Memtable {
    fn get(&self, key: &StorageKey) -> Option<&StorageLocation>;
    fn set(&mut self, key: StorageKey, value: StorageLocation);
    fn contains(&self, key: &StorageKey) -> bool;
    fn foreach<F>(&self, f: &mut F)
    where
        F: FnMut(&StorageKey, &StorageLocation);
    fn size(&self) -> u32;
    fn clear(&mut self);
}
