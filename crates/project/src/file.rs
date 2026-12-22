use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::directory::cannot_read;

pub const MAX_SIZE: u64 = 5 * 1024 * 1024;

#[derive(Clone)]
pub struct File {
    pub path: PathBuf,
    pub lines: Vec<String>,
}

impl File {
    pub fn read(path: &Path) -> io::Result<Self> {
        let text = read_text(path).map_err(|error| cannot_read(path, error))?;
        Ok(Self {
            path: path.to_path_buf(),
            lines: text.lines().map(str::to_owned).collect(),
        })
    }
}

pub fn read_text(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(io::Error::other("it is not a regular file"));
    }
    if metadata.len() > MAX_SIZE {
        return Err(io::Error::other("it is larger than 5 MB"));
    }
    decode(fs::read(path)?)
}

pub fn decode(content: Vec<u8>) -> io::Result<String> {
    String::from_utf8(content).map_err(|_| io::Error::other("it is not a text file"))
}
