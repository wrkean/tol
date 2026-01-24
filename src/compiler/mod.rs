use crate::compiler::{
    compiler_config::Config,
    error::{CompilerError, ErrorReporter},
};

pub mod compiler_config;
pub mod error;

pub struct CompilerCtx {
    current_source: Option<String>,
    error_reporter: ErrorReporter,
}

impl CompilerCtx {
    pub fn new() -> Self {
        Self {
            current_source: None,
            error_reporter: ErrorReporter::new(),
        }
    }

    pub fn add_error(&mut self, err: CompilerError) {
        self.error_reporter.add_error(err);
    }

    pub fn get_source(&self) -> Option<&str> {
        self.current_source.as_deref()
    }

    pub fn new_source(&mut self, new_source: String) {
        self.current_source = Some(new_source);
    }
}

pub struct Compiler {
    config: Config,
    ctx: CompilerCtx,
}

impl Compiler {
    pub fn new(config: Config) -> Self {
        Self {
            ctx: CompilerCtx::new(),
            config,
        }
    }

    pub fn compile(&mut self) {
        todo!()
    }
}
