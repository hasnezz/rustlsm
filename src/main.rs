use crate::blob::FSBlobManager;

mod blob;
mod bst;
mod engine;
mod memtable;
mod wal;

fn main() {
    let mngr = FSBlobManager::new(std::path::Path::new(".local/blobs").to_path_buf());
    mngr.init().expect("failed lol");
}
