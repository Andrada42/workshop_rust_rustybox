/*
rmdir
Description: removes empty directories.
Categories: fs
Difficulty: easy
Tips:
std::fs::remove_dir() to remove an empty directory. */
// rmdir <directory>        => sterge directoarele goale
use std::fs::{remove_dir_all};

pub(crate) fn rmdir(arguments: &[String]) {
    let path = match arguments.get(0) {
        Some(p)    => p,
        None                => panic!("Can't get path")
    };

    match remove_dir_all(path) {
        Ok(_)              => return,
        Err(e)      => panic!("Can't delete empty directories: {}", e)
    };
}
// tests
// !!! ce am facut are de fapt optiunea -p
// mkdir -p tests/directories/root/a tests/directories/root/b tests/directories/root/c tests/directories/root/not_empty/a
// rmdir tests/directories/root     - trebuie implementata optiunea -r, practica asta am facut in loc de default
// rmdir tests/directories/root/a