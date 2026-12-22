use std::{
    env,
    path::{Path, PathBuf},
};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn main() {
    let requested = env::args_os().nth(1).map(PathBuf::from);
    ui::run(folder_to_open(requested, Path::new(REPOSITORY)));
}

fn folder_to_open(requested: Option<PathBuf>, default: &Path) -> Option<PathBuf> {
    requested.or_else(|| default.is_dir().then(|| default.to_path_buf()))
}

#[cfg(test)]
mod tests;
