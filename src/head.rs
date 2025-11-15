use std::io::{BufRead, BufReader};
use std::fs::File;

pub(crate) fn head(arguments: &[String]) {
    let mut start_index = 0;
    let mut n = 10;

    if let Some(argument) = arguments.get(0) {
        if argument == "-n" || argument == "--number-of-lines" {
            let option_n = arguments.get(1);
            n = match option_n {
                Some(x) => x.parse().expect("Parsing failed"),
                None => panic!("Can't get number of lines")
            };
            start_index = 2;
        }
    }

    // Poate primi mai multe fisiere
    for path in arguments[start_index..].iter() {
        let file = match File::open(path)  {
            Ok(f)   => f,
            Err(e) => panic!("Can't open the file: {}", e)
        };
        let reader = BufReader::new(file);

        let lines = reader.lines();
        let first_n_lines = lines.take(n);

        for result_line in first_n_lines {
            if let Ok(line) = result_line {
                println!("{}", line);
            }
        }
    }
}
// teste
// head tests/head1
// head -n 4 tests/head1
// head tests/head1 tests/cat1 tests/cat2
// head -n 2 tests/head1 tests/cat1 tests/cat2