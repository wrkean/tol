use crate::compiler::{Compiler, GlobalCompilerCtx, compiler_config::Config, error::CompilerError};

pub fn run_compiler(config: Config) -> Result<(), CompilerError> {
    let mut global_ctx = GlobalCompilerCtx::new();
    let mut compiler = Compiler::new(&mut global_ctx);
    compiler.compile(config.input, true)?;

    Ok(())
}
