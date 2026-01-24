use crate::compiler::error::ErrorReporter;

pub mod compiler_config;
pub mod driver;
pub mod error;

pub struct Compiler {
    error_reporter: ErrorReporter,
    source_code: String,
}

impl Compiler {
    pub fn new(source_code: String) -> Self {
        Self {
            error_reporter: ErrorReporter::new(),
            source_code,
        }
    }

    pub fn compile(&mut self) {
        todo!()
    }
}
