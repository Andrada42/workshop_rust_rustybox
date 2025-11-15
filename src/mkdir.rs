use std::fs::{create_dir_all};

pub(crate) fn mkdir(arguments: &[String]) {
    
    for path in arguments.iter() {
        match create_dir_all(path) {
            Ok(p)           => p,
            Err(e)       => panic!("Failed to create directory: {}", e)
        };
    }
}
// tests
// rm -r tests/directories/*
// mkdir tests/directories/root/a/b/c tests/directories/root/1/2/3