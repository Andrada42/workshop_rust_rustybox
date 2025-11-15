use std::env as ENV;

pub(crate) fn env(arguments: &[String]) {
    for (key, value) in ENV::vars() {   // Functie din modul => ::
        if !value.is_empty() {                          // Afisam doar variabilele de mediu cu valori
            println!("{}={}", key, value);
        }
    }
}