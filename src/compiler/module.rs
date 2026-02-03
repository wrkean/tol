use std::{collections::HashMap, ffi::OsString, path::PathBuf, sync::Arc};

use crate::{
    compiler::error::ErrorReporter,
    parser::ast::{Ast, stmt::Stmt},
    semantic_analysis::{SymbolId, symbol::Symbol},
};

pub struct Module {
    symbols: Vec<Symbol>,
    global_scope: HashMap<String, SymbolId>,
    ast: Ast,
    module_name: OsString,
    source_path: PathBuf,
    error_reporter: ErrorReporter,
    source_code: Arc<str>,
}

impl Module {
    pub fn new(
        symbols: Vec<Symbol>,
        global_scope: HashMap<String, SymbolId>,
        ast: Ast,
        module_name: OsString,
        source_path: PathBuf,
        error_reporter: ErrorReporter,
        source_code: Arc<str>,
    ) -> Self {
        Self {
            symbols,
            global_scope,
            ast,
            module_name,
            source_path,
            error_reporter,
            source_code,
        }
    }

    pub fn ast(&self) -> &[Stmt] {
        &self.ast
    }

    pub fn error_reporter_mut(&mut self) -> &mut ErrorReporter {
        &mut self.error_reporter
    }

    /// Reports the errors produced by this module
    pub fn report_errors(&self) {
        for e in self.error_reporter.errors() {
            eprintln!(
                "{:?}",
                miette::Report::new(e.clone()).with_source_code(Arc::clone(&self.source_code))
            )
        }
    }
}
