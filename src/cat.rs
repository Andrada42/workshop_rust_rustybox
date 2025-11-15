use core::panic;
// imports
use std::io::{BufRead, BufReader};    //trait-ul BufRead si structura BufReader
use std::fs::File;


pub(crate) fn cat(arguments: &[String]) {
    //std::io::Lines
    // cat nume_fisier
    // Deschidem fisierul
    let path: String = arguments[0].clone();
    let file: File = match File::open(path)  {
        Ok(f)   => f,
        Err(e) => panic!("Can't open the file: {}", e)
    };
    let reader = BufReader::new(file);

    for result_line in reader.lines() {
        let line = match result_line {
            Ok(l) => l,
            Err(e) => panic!("Can't read line: {}", e)
        };
        // OBS: Nu trateaza diferit newline pe linie goala
        println!("{}", line);   // tests/cat<2|4> - nu afiseaza \n la final
    }
}