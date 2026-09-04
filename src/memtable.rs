#[derive(Debug, PartialEq, PartialOrd)]
pub struct StorageKey(pub Vec<u8>);

#[derive(Debug)]
pub struct StorageLocation {
    blob_id: u32,
    offset: u64,
    length: u64,
}

impl StorageLocation {
    pub const HEADER_SIZE: usize = 20;

    pub fn to_bytes(&self) -> [u8; Self::HEADER_SIZE] {
        let mut buf = [0u8; Self::HEADER_SIZE];

        buf[0..4].copy_from_slice(&self.blob_id.to_le_bytes());
        buf[4..12].copy_from_slice(&self.offset.to_le_bytes());
        buf[12..20].copy_from_slice(&self.length.to_le_bytes());

        buf
    }

    pub fn from_bytes(buf: &[u8; Self::HEADER_SIZE]) -> StorageLocation {
        let blob_id = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let offset = u64::from_le_bytes(buf[4..12].try_into().unwrap());
        let length = u64::from_le_bytes(buf[12..20].try_into().unwrap());

        Self {
            blob_id,
            offset,
            length,
        }
    }
}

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
