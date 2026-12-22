use std::{env, path::PathBuf};

fn main() {
    ui::run(env::args_os().nth(1).map(PathBuf::from));
}
