use std::path::PathBuf;

use crate::{compiler::error::ErrorReporter, parser::ast::Ast, semantic_analysis::symbol::Symbol};

pub struct Module {
    symbols: Vec<Symbol>,
    ast: Ast,
    module_name: String,
    source_path: PathBuf,
    error_reporter: ErrorReporter,
}
