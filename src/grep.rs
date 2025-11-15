use regex::Regex;
use std::io::{BufRead, BufReader};
use std::fs::File;


pub(crate) fn grep(arguments: &[String]) { 
    
    let regex_pattern = match arguments.get(0) {
        Some(p)    => p,
        None                => panic!("Can't get path")
    };

    let path = match arguments.get(1) {
        Some(p)    => p,
        None                => panic!("Can't get path")
    };

    let regex = match Regex::new(regex_pattern) {
        Ok(r)    => r,
        Err(e)   => panic!("Can't convert String to Regex")
    };

    // Deschidem fisierul
    let file: File = match File::open(path)  {
        Ok(f)   => f,
        Err(e) => panic!("Can't open the file: {}", e)
    };

    let reader = BufReader::new(file);

    // Iteram liniile fisierului
    for result_line in reader.lines() {
        let line = match result_line {
            Ok(l) => l,
            Err(e) => panic!("Can't read line: {}", e)
        };

        if regex.is_match(&line) {  // BORROWING
            println!("{}", line);
        }
    }
}
// tests
// echo -e "ABC123 aaa\nXYZ123 bbb\n aAbBcC a" > tests/grep/file
// grep 'A' tests/grep/file
// grep 'aaa' tests/grep/file
// grep '123*' tests/grep/file
// grep '\ba\b' tests/grep/file