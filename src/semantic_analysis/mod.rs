use std::collections::HashMap;

use crate::{
    compiler::error::ErrorReporter,
    parser::ast::Ast,
    semantic_analysis::{declare_pass::DeclarePassCtx, symbol::Symbol},
};

pub mod declare_pass;
pub mod symbol;

pub type SymbolId = usize;

pub struct Analyzer {
    global_scope: HashMap<String, SymbolId>,
    symbol_table: Vec<Symbol>,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            global_scope: HashMap::new(),
            symbol_table: Vec::new(),
        }
    }

    pub fn analyze(&mut self, ast: Ast, error_reporter: &mut ErrorReporter) {
        // Declare pass
        declare_pass::declare(
            &ast,
            DeclarePassCtx::new(&mut self.global_scope, &mut self.symbol_table),
            error_reporter,
        );

        // Analyzing pass
    }
}
