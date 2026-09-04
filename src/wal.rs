use crate::memtable::{StorageKey, StorageLocation};

use crc32fast::Hasher;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OpType {
    Put = 1,
    Delete = 2,
}

impl TryFrom<u8> for OpType {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OpType::Put),
            2 => Ok(OpType::Delete),
            _ => Err("Invalid OpType byte"),
        }
    }
}

struct WALEntryHeader {
    crc32: u32,
    lsn: u64,
    timestamp: u64,
    op_type: OpType,
    key_len: u16,
    value_len: u64,
}

impl WALEntryHeader {
    pub const HEADER_SIZE: usize = 31;

    pub fn to_bytes(&self) -> [u8; Self::HEADER_SIZE] {
        let mut buf = [0u8; Self::HEADER_SIZE];

        buf[0..4].copy_from_slice(&self.crc32.to_le_bytes());
        buf[4..12].copy_from_slice(&self.lsn.to_le_bytes());
        buf[12..20].copy_from_slice(&self.timestamp.to_le_bytes());
        buf[20] = self.op_type as u8;
        buf[21..23].copy_from_slice(&self.key_len.to_le_bytes());
        buf[23..31].copy_from_slice(&self.value_len.to_le_bytes());

        buf
    }

    pub fn from_bytes(buf: &[u8; Self::HEADER_SIZE]) -> Result<Self, &'static str> {
        let crc32 = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let lsn = u64::from_le_bytes(buf[4..12].try_into().unwrap());
        let timestamp = u64::from_le_bytes(buf[12..20].try_into().unwrap());
        let op_type = OpType::try_from(buf[20])?;
        let key_len = u16::from_le_bytes(buf[21..23].try_into().unwrap());
        let value_len = u64::from_le_bytes(buf[23..31].try_into().unwrap());

        Ok(Self {
            crc32,
            lsn,
            timestamp,
            op_type,
            key_len,
            value_len: value_len,
        })
    }
}

pub struct WAL {
    root: std::path::PathBuf,
    file: std::fs::File,
    counter: u64,
}

impl WAL {
    pub fn new(root: std::path::PathBuf) -> io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&root)?;

        Ok(Self {
            root,
            file,
            counter: 0,
        })
    }

    fn write(&mut self, key: &StorageKey, value: &StorageLocation) -> io::Result<()> {
        let key_len = key.0.len() as u16;
        let serliazed_value = value.to_bytes();
        let value_len = serliazed_value.len() as u64;

        let mut body: Vec<u8> = Vec::with_capacity(1000);
        body.extend_from_slice(&key_len.to_le_bytes());
        body.extend_from_slice(&key.0);
        body.extend_from_slice(&value_len.to_le_bytes());
        body.extend_from_slice(&serliazed_value);

        let mut hasher = Hasher::new();
        hasher.update(&body);

        let now_mc = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_micros() as u64;

        let header = WALEntryHeader {
            crc32: hasher.finalize(),
            lsn: self.counter.clone(),
            timestamp: now_mc,
            op_type: OpType::Put,
            key_len: key_len,
            value_len: value_len,
        };

        self.file.write_all(&header.to_bytes())?;
        self.file.write_all(&body)?;

        Ok(())
    }
}
