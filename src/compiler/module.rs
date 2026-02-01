use std::{collections::HashMap, ffi::OsString, path::PathBuf};

use crate::{
    compiler::error::ErrorReporter,
    parser::ast::Ast,
    semantic_analysis::{SymbolId, symbol::Symbol},
};

pub struct Module {
    symbols: Vec<Symbol>,
    global_scope: HashMap<String, SymbolId>,
    ast: Ast,
    module_name: OsString,
    source_path: PathBuf,
    error_reporter: ErrorReporter,
}

impl Module {
    pub fn new(
        symbols: Vec<Symbol>,
        global_scope: HashMap<String, SymbolId>,
        ast: Ast,
        module_name: OsString,
        source_path: PathBuf,
        error_reporter: ErrorReporter,
    ) -> Self {
        Self {
            symbols,
            global_scope,
            ast,
            module_name,
            source_path,
            error_reporter,
        }
    }
}
