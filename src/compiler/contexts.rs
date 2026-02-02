use std::{rc::Rc, sync::Arc};

use crate::{
    compiler::{error::ErrorReporter, module::Module},
    lexer::token::Token,
    parser::ast::{Ast, stmt::Stmt},
};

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

    pub fn add_module(&mut self, module: Rc<Module>) {
        self.module_table.push(module);
    }

    pub fn set_main_module(&mut self, module: Rc<Module>) {
        self.main_module = Some(module);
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
