use std::{fs, sync::Arc};

use crate::compiler::{Compiler, GlobalCompilerCtx, compiler_config::Config, error::CompilerError};

pub fn run_compiler(config: Config) -> Result<(), CompilerError> {
    let root_source = fs::read_to_string(&config.input)?;
    let root_source: Arc<str> = Arc::from(root_source);

    let mut global_ctx = GlobalCompilerCtx::new();
    let mut compiler = Compiler::new(&mut global_ctx);
    compiler.compile(Arc::clone(&root_source));

    Ok(())
}
