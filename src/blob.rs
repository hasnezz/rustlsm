use regex::Regex;
use std::{
    collections::HashMap,
    io::{self, Error},
    path::PathBuf,
};

use crate::memtable::StorageLocation;

pub trait BlobManager {
    fn store(value: [u8]) -> StorageLocation;
    fn retrieve(location: &StorageLocation) -> [u8];
    fn compact(blob_id: u32) -> Result<(), Error>;
}

struct Blob {
    version: u8,
    id: u32,
    flags: u16,
    size: u64,
    count: u32,
}

struct Manifest {
    max_blob_id: u32,
    blobs: HashMap<u32, Blob>,
}

pub struct FSBlobManager {
    root: PathBuf,
    debug: bool,
}

impl FSBlobManager {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root: root,
            debug: true,
        }
    }

    pub fn init(&self) -> io::Result<()> {
        let blob_regex = Regex::new(r"^blob_\d*\.bin$").unwrap();

        let entries = std::fs::read_dir(&self.root)?
            .map(|res| res.map(|e| e.path()))
            .filter(|res| match res {
                Ok(path) => {
                    path.is_file()
                        && path
                            .file_name()
                            .and_then(|os_str| os_str.to_str())
                            .map(|name| blob_regex.is_match(name))
                            .unwrap_or(false)
                }
                Err(_) => false,
            })
            .collect::<Result<Vec<_>, io::Error>>()?;

        if self.debug {
            for entry in entries {
                let filename = entry
                    .file_name()
                    .and_then(|os_str| os_str.to_str())
                    .unwrap();

                println!(
                    "found blob file {} with id {}",
                    filename,
                    blob_filename_to_id(filename).unwrap(),
                );
            }
        }

        Ok(())
    }
}

pub struct InMemoryBlobManager {}

fn blob_filename_to_id(filename: &str) -> Option<u32> {
    filename
        .strip_prefix("blob_")
        .and_then(|f| f.strip_suffix(".bin"))
        .and_then(|f| f.parse::<u32>().ok())
}

fn blob_id_to_filename(id: u32) -> String {
    format!("blob_{}.bin", id)
}
