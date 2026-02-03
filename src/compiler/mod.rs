pub const TOL_SLICE_TYPE_NAME: &str = "TolArray_";

use std::{
    fs::{self, File},
    mem,
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

use crate::{
    codegen::codegenerator::CodeGenerator,
    common,
    compiler::{
        contexts::{CurrentCompilationCtx, GlobalCompilerCtx},
        error::CompilerError,
        module::Module,
    },
    lexer::Lexer,
    parser::Parser,
    semantic_analysis::{Analyzer, AnalyzerCtx},
};

pub mod compiler_config;
pub mod contexts;
pub mod driver;
pub mod error;
pub mod module;

pub struct Compiler<'global> {
    ctx: &'global mut GlobalCompilerCtx,
}

impl<'global> Compiler<'global> {
    pub fn new(ctx: &'global mut GlobalCompilerCtx) -> Self {
        Self { ctx }
    }

    // TODO: Accept something that supports multiple types later (?)
    //
    /// Compiles file in the given path
    pub fn compile(&mut self, source_path: PathBuf, is_main: bool) -> Result<(), CompilerError> {
        let source_code = fs::read_to_string(&source_path)?;
        let source_code: Arc<str> = Arc::from(source_code);
        let module_name = common::get_module_name(&source_path)?;
        let mut current_ctx = CurrentCompilationCtx::new(Arc::clone(&source_code));

        self.lex(&mut current_ctx, &source_code);
        self.parse(&mut current_ctx);
        let mut analyzer_ctx = self.analyze(&mut current_ctx);
        self.codegen(&mut current_ctx)?;

        // Take and pass ownership of values needed by the module
        let global_scope = mem::take(analyzer_ctx.global_scope_mut());
        let symbols = mem::take(analyzer_ctx.symbol_table_mut());
        let ast = mem::take(current_ctx.ast_mut());
        let error_reporter = mem::take(current_ctx.error_reporter_mut());
        let source_code = current_ctx.source_code_arc();

        let module = Rc::new(Module::new(
            symbols,
            global_scope,
            ast,
            module_name,
            source_path,
            error_reporter,
            source_code,
        ));

        if is_main {
            self.ctx.set_main_module(Rc::clone(&module));
            self.ctx.add_module(Rc::clone(&module));
        } else {
            self.ctx.add_module(Rc::clone(&module));
        }

        Ok(())
    }

    fn lex(&mut self, current_ctx: &mut CurrentCompilationCtx, source_code: &str) {
        let mut lexer = Lexer::new(current_ctx, source_code);
        lexer.lex();
        let tokens = current_ctx.tokens();
        for tok in tokens.iter() {
            println!("{:?} => {}", tok.kind(), tok.lexeme());
        }
    }

    fn parse(&mut self, current_ctx: &mut CurrentCompilationCtx) {
        let mut parser = Parser::new(current_ctx);
        parser.parse();
        for stmt in current_ctx.ast() {
            println!("{:#?}", stmt);
        }
    }

    fn analyze(&mut self, current_ctx: &mut CurrentCompilationCtx) -> AnalyzerCtx {
        let mut analyzer = Analyzer::new(current_ctx, &mut self.ctx);
        analyzer.analyze();

        mem::take(analyzer.ctx())
    }

    fn codegen(&mut self, current_ctx: &mut CurrentCompilationCtx) -> Result<(), CompilerError> {
        let output_file = match &self.ctx.config().output {
            Some(p) => File::create(p),
            None => File::create("out.c"),
        }?;
        let mut codegen = CodeGenerator::new(current_ctx, output_file);
        codegen.generate();

        Ok(())
    }
}
