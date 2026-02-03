use std::{rc::Rc, sync::Arc};

use crate::{
    compiler::{compiler_config::Config, error::ErrorReporter, module::Module},
    lexer::token::Token,
    parser::ast::{Ast, stmt::Stmt},
};

pub struct GlobalCompilerCtx {
    config: Config,
    module_table: Vec<Rc<Module>>,
    main_module: Option<Rc<Module>>,
}

impl GlobalCompilerCtx {
    pub fn new(config: Config) -> Self {
        Self {
            // errors: Vec::new(),
            config,
            module_table: Vec::new(),
            main_module: None,
        }
    }

    pub fn add_module(&mut self, module: Rc<Module>) {
        self.module_table.push(module);
    }

    pub fn set_main_module(&mut self, module: Rc<Module>) {
        self.main_module = Some(module);
    }

    pub fn main_module(&self) -> Option<&Rc<Module>> {
        self.main_module.as_ref()
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn module_table(&self) -> &[Rc<Module>] {
        &self.module_table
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
        let source_code: Arc<str> = Arc::from(source_code);
        let mut error_reporter = ErrorReporter::new();
        error_reporter.with_source_code(Arc::clone(&source_code));

        Self {
            error_reporter,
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
