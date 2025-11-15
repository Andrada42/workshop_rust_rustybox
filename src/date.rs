use chrono::{DateTime, Local, Utc};


pub(crate) fn date(arguments: &[String]) {      // pub(crate) = public inside the crate but not outside
    // Verificam daca s-a transmis si o optiune
    let mut start_index = 0;
    if let Some(argument) = arguments.get(0) {
        if argument == "-u" || argument == "--utc" {
            start_index = 1;
        }
    }

    // Afisam data + timpul local si UTC
    let local_date: DateTime<Local> = Local::now();
    let utc_date: DateTime<Utc> = Utc::now();
    println!("Local: {}", local_date.format("%d/%m/%Y %H:%M"));
    println!("UTC:   {}", utc_date.format("%d/%m/%Y %H:%M"));
}