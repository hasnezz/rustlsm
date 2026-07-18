trait Memtable {
    fn get(&self, key: &[u8]) -> Option<&[u8]>;
    fn set(&mut self, key: [u8], value: [u8]);
    fn foreach<F>(&self, f: &mut F)
    where
        F: FnMut(&[u8], &[u8]);
    fn size(&self) -> u32;
    fn clear(&mut self);
}
