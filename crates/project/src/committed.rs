use std::{ffi::OsString, io, path::Path};

use crate::{
    file::{self, MAX_SIZE},
    git,
};

const LINK_MODE: &str = "120000";
const SUBMODULE_MODE: &str = "160000";

pub struct Committed {
    pub id: String,
    mode: String,
    size: u64,
}

impl Committed {
    pub fn find(path: &Path) -> Option<Self> {
        let arguments = ["ls-tree", "-l", "-z", "HEAD"].map(OsString::from);
        let (folder, name) = locate("./", path)?;
        let output = git::run(folder, &[&arguments[..], &[name]].concat())?;
        parse(&String::from_utf8_lossy(&output))
    }

    pub fn read(&self, path: &Path) -> io::Result<String> {
        if self.mode == LINK_MODE {
            return Err(io::Error::other("it is a symbolic link"));
        }
        if self.mode == SUBMODULE_MODE {
            return Err(io::Error::other("it is a submodule"));
        }
        if self.size > MAX_SIZE {
            return Err(io::Error::other(
                "its committed version is larger than 5 MB",
            ));
        }
        let content = read_content(path);
        file::decode(content.ok_or_else(|| io::Error::other("git cannot read it"))?)
    }
}

fn read_content(path: &Path) -> Option<Vec<u8>> {
    let arguments = ["cat-file", "--filters"].map(OsString::from);
    let (folder, name) = locate("HEAD:./", path)?;
    git::run(folder, &[&arguments[..], &[name]].concat())
}

fn locate<'a>(prefix: &str, path: &'a Path) -> Option<(&'a Path, OsString)> {
    let folder = path.ancestors().skip(1).find(|folder| folder.is_dir())?;
    let mut name = OsString::from(prefix);
    name.push(path.strip_prefix(folder).ok()?);
    Some((folder, name))
}

fn parse(line: &str) -> Option<Committed> {
    let mut fields = line.split('\t').next()?.split_whitespace();
    let (mode, _kind, id) = (fields.next()?, fields.next()?, fields.next()?);
    Some(Committed {
        id: id.to_owned(),
        mode: mode.to_owned(),
        size: fields.next()?.parse().unwrap_or(0),
    })
}
