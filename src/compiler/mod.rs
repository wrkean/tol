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
        compiler_config::Config,
        error::{CompilerError, ErrorReporter},
        module::Module,
    },
    lexer::{Lexer, token::Token},
    parser::{
        Parser,
        ast::{Ast, stmt::Stmt},
    },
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

pub struct CurrentCompilationCtx {
    error_reporter: ErrorReporter,
    tokens: Vec<Token>,
    ast: Ast,
    source_code: Arc<str>,
}

impl CurrentCompilationCtx {
    pub fn new(source_code: Arc<str>) -> Self {
        Self {
            error_reporter: ErrorReporter::new(),
            tokens: Vec::new(),
            ast: Ast::new(),
            source_code,
        }
    }

    pub fn error_reporter_mut(&mut self) -> &mut ErrorReporter {
        &mut self.error_reporter
    }

    pub fn source_code(&self) -> &str {
        &self.source_code
    }

    pub fn tokens_mut(&mut self) -> &mut Vec<Token> {
        &mut self.tokens
    }

    pub fn set_tokens(&mut self, tokens: Vec<Token>) {
        self.tokens = tokens;
    }

    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    pub fn ast_mut(&mut self) -> &mut Ast {
        &mut self.ast
    }

    pub fn set_ast(&mut self, ast: Ast) {
        self.ast = ast;
    }

    pub fn ast(&self) -> &[Stmt] {
        &self.ast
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
    /// Compiles file in the given path
    pub fn compile(&mut self, source_path: PathBuf) -> Result<Rc<Module>, CompilerError> {
        let source_code = fs::read_to_string(&source_path)?;
        let source_code: Arc<str> = Arc::from(source_code);
        let module_name = common::get_module_name(&source_path)?;

        let mut current_ctx = CurrentCompilationCtx::new(Arc::clone(&source_code));

        let mut lexer = Lexer::new(&mut current_ctx, &source_code);
        lexer.lex();
        let tokens = current_ctx.tokens();
        for tok in tokens.iter() {
            println!("{:?} => {}", tok.kind(), tok.lexeme());
        }

        let mut parser = Parser::new(&mut current_ctx);
        parser.parse();
        let ast = current_ctx.ast();
        for stmt in ast.iter() {
            println!("{:#?}", stmt);
        }

        let mut analyzer = Analyzer::new(&mut current_ctx);
        analyzer.analyze();

        let analyzer_ctx = analyzer.ctx();
        let global_scope = mem::take(analyzer_ctx.global_scope_mut());
        let symbols = mem::take(analyzer_ctx.symbol_table_mut());
        let ast = mem::take(current_ctx.ast_mut());
        let error_reporter = mem::take(current_ctx.error_reporter_mut());

        let module = Module::new(
            symbols,
            global_scope,
            ast,
            module_name,
            source_path,
            error_reporter,
        );

        Ok(Rc::new(module))
    }
}
