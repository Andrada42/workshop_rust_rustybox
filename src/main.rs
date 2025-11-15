// Declare the echo module used to implement echo command
// simple/easy
mod echo;
mod cat;
mod date;
mod env;
mod head;
mod ln;
mod mkdir;
mod mv;
mod pwd;
mod rmdir;
// medium
mod grep;
mod rm;
mod sleep;
mod stat;
mod tail;
mod time;
mod touch;
mod wc;


fn main() {
    // Retrieve the list of arguments
    let arguments: Vec<String> = std::env::args().collect();

    // Check if a command was specified
    let command = match arguments.get(1) {
        // Instead of panicking, you can display a help message with the list of all possible
        // commands.
        None => panic!("No command provided"),
        Some(command) => command,
    };

    // Check what command the user specified
    match command.as_str() {
        // Call the appropiate function. Since echo() function is defined in another module, we have
        // to use the full path.
        //
        // Also, the echo argument takes some arguments. Pass them to the command.
        "echo"  => echo::echo(&arguments[2..]),     // arguments[0] = command name (cargo)
        "cat"   => cat::cat(&arguments[2..]),
        "date"  => date::date(&arguments[2..]),
        "env"   => env::env(&arguments[2..]),
        "head"  => head::head(&arguments[2..]),
        "ln"    => ln::ln(&arguments[2..]),
        "mkdir" => mkdir::mkdir(&arguments[2..]),   // De modificat optiunile
        "mv"    => mv::mv(&arguments[2..]),
        "pwd"   => pwd::pwd(),
        "rmdir" => rmdir::rmdir(&arguments[2..]),   // De modificat optiunile !!! din cauza lui nu merge bine rm -d
        // medium
        "grep"  => grep::grep(&arguments[2..]),
        "rm"    => rm::rm(&arguments[2..]),         // De verificat dupa ce modific rmdir
        "sleep" => sleep::sleep(&arguments[2..]),
        "stat"  => stat::stat(&arguments[2..]),
        "tail"  => tail::tail(&arguments[2..]),
        "time"  => time::time(&arguments[2..]),
        "touch" => touch::touch(&arguments[2..]),
        "wc"    => wc::wc(&arguments[2..]),


        _ => panic!("Unrecognized command"),
    }
}
