use std::env::{current_dir};

pub(crate) fn pwd() {
    match current_dir() {
        Ok(path)           => println!("{}", path.display()),   // OBS: nu e String ci PathBuf
        Err(e)            => panic!("Can't get the current_directory_name")
    };
}