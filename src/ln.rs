use std::os::unix::fs::{symlink};
use std::fs::{hard_link};

// ln <TARGET> <LINK_NAME>

pub(crate) fn ln(arguments: &[String]) {
    let mut start_index = 0;

    if let Some(argument) = arguments.get(0) {
        if argument == "-s" || argument == "--symbolic" {
            start_index = 1;
        }
    }

    let target_name: &String = match arguments.get(start_index) {
        Some(s)     => s,
        None                 => panic!("Failed to get target_name")
    };
    let link_name: &String = match arguments.get(start_index + 1) {
        Some(s)     => s,
        None                 => panic!("Failed to get link_name")
    };

    if start_index == 0 {       // Create hard link
        let h = match hard_link(target_name, link_name) {
            Ok(l)   => l,
            Err(e)    => panic!("{}", e)
        };
    } else {                    // Create symbolic link
        let s = match symlink(target_name, link_name) {
            Ok(l)   => l,
            Err(e)    => panic!("{}", e)
        };
    }
}
// teste
// rm links/c1 links/h1 links/c2

// ln tests/cat1 tests/links/c1
// ln tests/head1 tests/links/h1
// ln -s tests/cat2 tests/links/c2
// verificare

// cd tests/links
// ls -l
// daca are l la inceput => symbolic link

// cd tests
// ls -il -R ../
// daca primul numar al hardlink-ului e acelasi cu cel al fisierului initial => hard link
