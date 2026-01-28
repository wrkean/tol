use std::collections::{HashMap, hash_map::Entry};

use crate::{
    compiler::error::{CompilerError, ErrorReporter},
    lexer::token::Span,
    parser::ast::stmt::{Stmt, StmtKind},
    semantic_analysis::{
        SymbolId,
        symbol::{Symbol, SymbolKind},
    },
};

pub struct DeclarePassCtx<'anlyzr> {
    global_scope: &'anlyzr mut HashMap<String, SymbolId>,
    symbol_table: &'anlyzr mut Vec<Symbol>,
}

impl<'anlyzr> DeclarePassCtx<'anlyzr> {
    pub fn new(
        global_scope: &'anlyzr mut HashMap<String, SymbolId>,
        symbol_table: &'anlyzr mut Vec<Symbol>,
    ) -> Self {
        Self {
            global_scope,
            symbol_table,
        }
    }
}

/// Declare all global statements into the global scope
pub fn declare(stmts: &[Stmt], mut ctx: DeclarePassCtx, error_reporter: &mut ErrorReporter) {
    for stmt in stmts.iter() {
        if let Err(e) = declare_stmt(stmt, &mut ctx) {
            error_reporter.add_error(e);
        }
    }
}

fn declare_stmt(stmt: &Stmt, ctx: &mut DeclarePassCtx) -> Result<(), CompilerError> {
    match stmt.kind() {
        StmtKind::AngDapat { .. } => declare_angdapat(stmt, ctx),
        StmtKind::Paraan { .. } => declare_paraan(stmt, ctx),
        _ => Ok(()),
    }
}

fn declare_angdapat(stmt: &Stmt, ctx: &mut DeclarePassCtx) -> Result<(), CompilerError> {
    let StmtKind::AngDapat {
        is_mut, ident, ty, ..
    } = stmt.kind()
    else {
        unreachable!()
    };

    let kind = SymbolKind::Var {
        is_mut: *is_mut,
        ty: ty.to_owned(),
    };
    declare_symbol(ident.lexeme(), kind, ident.span(), ctx)?;

    Ok(())
}

fn declare_paraan(stmt: &Stmt, ctx: &mut DeclarePassCtx) -> Result<(), CompilerError> {
    let StmtKind::Paraan {
        ident,
        params,
        return_ty,
        ..
    } = stmt.kind()
    else {
        unreachable!()
    };

    let kind = SymbolKind::Fn {
        ret_ty: return_ty.to_owned(),
        params: params.iter().map(|p| p.ty().to_owned()).collect(),
    };
    declare_symbol(ident.lexeme(), kind, ident.span(), ctx)?;

    Ok(())
}

fn declare_symbol(
    name: &str,
    kind: SymbolKind,
    relevant_span: Span,
    ctx: &mut DeclarePassCtx,
) -> Result<(), CompilerError> {
    let name = name.to_string();
    match ctx.global_scope.entry(name.clone()) {
        Entry::Vacant(entry) => {
            let id = ctx.symbol_table.len();
            ctx.symbol_table
                .push(Symbol::new(name, kind, relevant_span));
            entry.insert(id);
            Ok(())
        }
        Entry::Occupied(entry) => {
            let declared_span = ctx.symbol_table[*entry.get()].span().into();
            Err(CompilerError::Redeclaration {
                declared_span,
                redeclared_span: relevant_span.into(),
            })
        }
    }
}
