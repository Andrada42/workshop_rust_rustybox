/*
sleep
Description: blocks the terminal for the specified duration. The duration is specified in the following way:
-s/--seconds SECONDS
-m/--milliseconds MILLISECONDS
Categories: time, thread
Difficulty: medium
Tips:
std::thread::sleep to block a thread. */
use std::thread::sleep as SLEEP;
use std::time;

// OBS: comanda difera de sleep unde se folosesc sufixe
// Implementata doar pentru numere naturale, nu si rationale pozitive

pub(crate) fn sleep(arguments: &[String]) { 
    let mut option = 0;
    if let Some(argument) = arguments.get(0) {
        if argument == "-s" || argument == "--seconds" {
            option = 1;
        } else if argument == "-m" || argument == "--milliseconds" {
            option = 2;
        }
    } else {
        panic!("No option specificed");
    }
    
    // Acum garantat avem o optiune
    
    let string_duration = match arguments.get(1) {
        Some(i)   => i,
        None  => panic!("Can't get duration")
    };
    let int_duration = match string_duration.parse() {
        Ok(i)   => i,
        Err(e)  => panic!("Can't convert string to int: {}", e)
    };

    let mut duration;
    if option == 1 {
        duration = time::Duration::from_secs(int_duration);
    } else {
        duration = time::Duration::from_millis(int_duration);
    }

    SLEEP(duration);

}
// tests
// sleep -s 5
// sleep -m 50
// sleep -m 500
