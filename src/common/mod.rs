use std::{ffi::OsString, fs::OpenOptions, io::Write, path::Path};

use crate::compiler::error::CompilerError;

pub mod macros;

pub fn log(message: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("compiler.log")
        .unwrap();

    writeln!(file, "{message}").unwrap();
}

pub fn get_module_name(path: &Path) -> Result<OsString, CompilerError> {
    path.file_stem()
        .ok_or(CompilerError::Custom {
            error_msg: format!("hindi makuha ang filename ng `{:?}`", path),
            labels: vec![],
            help: None,
        })
        .map(|s| s.to_owned())
}
