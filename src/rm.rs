use crate::rmdir::{rmdir};
use std::fs::{remove_file, remove_dir_all};
// rm simple => sterge doar fisiere
pub(crate) fn rm(arguments: &[String]) {
    let mut startindex = 0;
    if let Some(argument) = arguments.get(0) {
        if argument == "-r" || argument == "--recursive" {
            startindex = 1;
            // DAR, e posibil sa fie si -d apoi
            if let Some(argument) = arguments.get(1) {
                if argument == "-d" || argument == "--dir"{
                    startindex = 2;
                }
            }
        } else if argument == "-d" || argument == "--dir" {
            startindex = 1;
            // La fel ca mai sus, e posibil sa fie si -r apoi
            if let Some(argument) = arguments.get(1) {
                if argument == "-r" || argument == "--recursive"{
                    startindex = 2;
                }
            }
            rmdir(&arguments[startindex..]);
            return;
        }
    }
    let path = match arguments.get(startindex) {
        Some(p)    => p,
        None                => panic!("Can't get path")
    };

    if startindex == 0 {    // Cazul default
        match remove_file(path) {
            Ok(_)   => return,
            Err(e)  => panic!("Can't remove file: {}", e)
        }
    } else {                // Cazul -r
        match remove_dir_all(path) {
            Ok(_)   => return,
            Err(e)  => panic!("Can't remove all directories: {}", e)
        }
    }
    
}
// tests
// mkdir -p tests/directories/root/a tests/directories/root/b tests/directories/root/c tests/directories/root/not_empty/a
// touch tests/directories/root/not_empty/a/file
// rm tests/directories/root/not_empty/a/file
// rm -d tests/directories/root/a
// rm -d tests/directories/root/not_empty       => ar trebui sa dea EROARE, dar momentan rmdir e bydefault recursiv (nu ar trebui)
// rm -rd tests/directories/root/not_empty      => face de fapt ce face -r (optiunea -r e mai puternica decat -d)
// rm -r tests/directories/root