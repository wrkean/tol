use std::{fs::OpenOptions, io::Write};

pub mod macros;

pub fn log(message: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("compiler.log")
        .unwrap();

    writeln!(file, "{message}").unwrap();
}
