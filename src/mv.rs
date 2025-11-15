use std::fs::{rename};

pub(crate) fn mv(arguments: &[String]) {
    let source_name = match arguments.get(0) {
        Some(s)    => s,
        None                => panic!("Can'tget source_name")
    };

    let destination_name = match  arguments.get(1) {
        Some(s)    => s,
        None                => panic!("Can'tget source_name")
    };


    match rename(source_name, destination_name) {
        Ok(_)       => return,
        Err(e)   => panic!("Can't rename the file: {}", e)
    }
}
// tests
// rm tests/rename/*
// echo "This is the same file as 'initial'" > tests/rename/initial
// mv tests/rename/initial tests/rename/final