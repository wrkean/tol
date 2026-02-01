use std::{
    fs::{self, File},
    rc::Rc,
    sync::Arc,
};

use crate::{
    codegen::codegenerator::CodeGenerator,
    compiler::{
        compiler_config::Config,
        error::{CompilerError, ErrorReporter},
        module::Module,
    },
    lexer::Lexer,
    parser::Parser,
    semantic_analysis::Analyzer,
};

pub mod compiler_config;
pub mod driver;
pub mod error;
pub mod module;

pub struct GlobalCompilerCtx {
    // errors: Vec<ErrorReporter>,
    module_table: Vec<Rc<Module>>,
    main_module: Option<Rc<Module>>,
}

impl GlobalCompilerCtx {
    pub fn new() -> Self {
        Self {
            // errors: Vec::new(),
            module_table: Vec::new(),
            main_module: None,
        }
    }
}

pub struct Compiler<'global> {
    ctx: &'global mut GlobalCompilerCtx,
}

impl<'global> Compiler<'global> {
    pub fn new(ctx: &'global mut GlobalCompilerCtx) -> Self {
        Self { ctx }
    }

    // TODO: Accept something that supports multiple types later (?)
    //
    /// Compiles given source
    pub fn compile(&mut self, source_code: Arc<str>) {
        let mut error_reporter = ErrorReporter::new();
        let mut lexer = Lexer::new(&source_code, Some(&mut error_reporter));
        let tokens = lexer.lex();
        for tok in tokens.iter() {
            println!("{:?} => {}", tok.kind(), tok.lexeme());
        }
        let mut parser = Parser::new(tokens, &mut error_reporter);
        let mut ast = parser.parse();
        for stmt in ast.iter() {
            println!("{:#?}", stmt);
        }

        let mut analyzer = Analyzer::new();
        analyzer.analyze(&mut ast, &mut error_reporter);
    }
}
