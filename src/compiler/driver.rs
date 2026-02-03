use crate::{
    codegen::codegenerator::CodeGenerator,
    compiler::{Compiler, GlobalCompilerCtx, compiler_config::Config, error::CompilerError},
};

pub fn run_compiler(config: Config) -> Result<(), CompilerError> {
    let source_path = config.input.clone();
    let mut global_ctx = GlobalCompilerCtx::new(config);
    let mut compiler = Compiler::new(&mut global_ctx);
    compiler.compile(source_path, true)?;
    report_errors(&global_ctx);

    let mut codegen = CodeGenerator::new(&global_ctx)?;
    codegen.generate()?;

    Ok(())
}

fn report_errors(global_ctx: &GlobalCompilerCtx) {
    for modl in global_ctx.module_table() {
        modl.report_errors();
    }
}
