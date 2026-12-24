//! The ZIP archive that a spreadsheet is stored in.

use std::io::{Read, Write};

use flate2::{Compression, Crc, read::DeflateDecoder, write::DeflateEncoder};

const LOCAL_HEADER: u32 = 0x0403_4b50;
const CENTRAL_HEADER: u32 = 0x0201_4b50;
const END_OF_DIRECTORY: u32 = 0x0605_4b50;
const DEFLATED: u16 = 8;

/// Files in a spreadsheet that are larger than this are not read (they may be made to fill up the
/// memory)
const MAX_FILE_SIZE: u64 = 256 * 1024 * 1024;

pub struct Archive<'a> {
    data: &'a [u8],
    entries: Vec<Entry<'a>>,
}

struct Entry<'a> {
    name: &'a [u8],
    method: u16,
    compressed_size: usize,
    header: usize,
}

impl<'a> Archive<'a> {
    pub fn open(data: &'a [u8]) -> Option<Self> {
        // The end of the directory is at the end of the file, only followed by a comment
        let last = data.len().checked_sub(22)?;
        let end = (0..=last)
            .rev()
            .find(|&position| read_u32(data, position) == Some(END_OF_DIRECTORY))?;
        let count = read_u16(data, end + 10)?;
        let mut position = read_u32(data, end + 16)? as usize;

        let mut entries = Vec::new();
        for _ in 0..count {
            if read_u32(data, position)? != CENTRAL_HEADER {
                return None;
            }
            let [name, extra, comment] =
                [28, 30, 32].map(|offset| read_u16(data, position + offset));
            let name_end = position + 46 + usize::from(name?);
            entries.push(Entry {
                name: data.get(position + 46..name_end)?,
                method: read_u16(data, position + 10)?,
                compressed_size: read_u32(data, position + 20)? as usize,
                header: read_u32(data, position + 42)? as usize,
            });
            position = name_end + usize::from(extra?) + usize::from(comment?);
        }
        Some(Self { data, entries })
    }

    /// Reads a file as text.
    pub fn read(&self, name: &str) -> Option<String> {
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(name.as_bytes()))?;
        let [name_length, extra_length] =
            [26, 28].map(|offset| read_u16(self.data, entry.header + offset));
        let start = entry.header + 30 + usize::from(name_length?) + usize::from(extra_length?);
        let content = self.data.get(start..)?.get(..entry.compressed_size)?;

        let mut text = String::new();
        if entry.method == DEFLATED {
            DeflateDecoder::new(content)
                .take(MAX_FILE_SIZE)
                .read_to_string(&mut text)
                .ok()?;
        } else {
            text.push_str(str::from_utf8(content).ok()?);
        }
        Some(text)
    }
}

fn read_u16(data: &[u8], position: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        data.get(position..)?.first_chunk().copied()?,
    ))
}

fn read_u32(data: &[u8], position: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        data.get(position..)?.first_chunk().copied()?,
    ))
}

/// Creates an archive in memory.
#[derive(Default)]
pub struct ArchiveWriter {
    data: Vec<u8>,
    directory: Vec<u8>,
    count: u16,
}

impl ArchiveWriter {
    pub fn add(&mut self, name: &str, content: &str) {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
        encoder
            .write_all(content.as_bytes())
            .expect("writing to memory does not fail");
        let compressed = encoder.finish().expect("writing to memory does not fail");
        let mut crc = Crc::new();
        crc.update(content.as_bytes());

        // The fields that the local header and the one in the directory have in common
        let mut fields = Vec::new();
        for value in [20, 0, DEFLATED, 0, DATE] {
            push_u16(&mut fields, value);
        }
        for value in [crc.sum(), compressed.len() as u32, content.len() as u32] {
            push_u32(&mut fields, value);
        }
        push_u16(&mut fields, name.len() as u16);
        push_u16(&mut fields, 0);

        let offset = self.data.len() as u32;
        push_u32(&mut self.data, LOCAL_HEADER);
        self.data.extend_from_slice(&fields);
        self.data.extend_from_slice(name.as_bytes());
        self.data.extend_from_slice(&compressed);

        push_u32(&mut self.directory, CENTRAL_HEADER);
        push_u16(&mut self.directory, 20);
        self.directory.extend_from_slice(&fields);
        self.directory.extend_from_slice(&[0; 10]);
        push_u32(&mut self.directory, offset);
        self.directory.extend_from_slice(name.as_bytes());
        self.count += 1;
    }

    pub fn finish(mut self) -> Vec<u8> {
        let offset = self.data.len() as u32;
        self.data.extend_from_slice(&self.directory);
        push_u32(&mut self.data, END_OF_DIRECTORY);
        for value in [0, 0, self.count, self.count] {
            push_u16(&mut self.data, value);
        }
        push_u32(&mut self.data, self.directory.len() as u32);
        push_u32(&mut self.data, offset);
        push_u16(&mut self.data, 0);
        self.data
    }
}

/// January 1, 1980, the first date that the format can store
const DATE: u16 = 1 << 5 | 1;

fn push_u16(data: &mut Vec<u8>, value: u16) {
    data.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(data: &mut Vec<u8>, value: u32) {
    data.extend_from_slice(&value.to_le_bytes());
}
