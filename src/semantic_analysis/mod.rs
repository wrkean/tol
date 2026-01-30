use std::collections::HashMap;

use crate::semantic_analysis::symbol::Symbol;
use crate::{compiler::error::ErrorReporter, parser::ast::Ast};

pub mod declare_pass;
pub mod symbol;

pub type SymbolId = usize;

pub struct AnalyzerCtx {
    global_scope: HashMap<String, SymbolId>,
    symbol_table: Vec<Symbol>,
}

impl AnalyzerCtx {
    pub fn new() -> Self {
        Self {
            global_scope: HashMap::new(),
            symbol_table: Vec::new(),
        }
    }

    pub fn global_scope_mut(&mut self) -> &mut HashMap<String, SymbolId> {
        &mut self.global_scope
    }

    pub fn symbol_table_mut(&mut self) -> &mut Vec<Symbol> {
        &mut self.symbol_table
    }
}

pub struct Analyzer {
    ctx: AnalyzerCtx,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            ctx: AnalyzerCtx::new(),
        }
    }

    pub fn analyze(&mut self, ast: Ast, error_reporter: &mut ErrorReporter) {
        // Declare pass
        declare_pass::declare(&ast, &mut self.ctx, error_reporter);

        // Analyzing pass
    }
}
