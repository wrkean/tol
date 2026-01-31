use std::collections::hash_map::Entry;

use crate::{
    compiler::error::{CompilerError, ErrorReporter},
    lexer::token::Span,
    parser::ast::stmt::{Stmt, StmtKind},
    semantic_analysis::{
        AnalyzerCtx,
        symbol::{Symbol, SymbolKind},
    },
    toltype::TolType,
};

/// Declare all global statements into the global scope
pub fn declare(stmts: &[Stmt], ctx: &mut AnalyzerCtx, error_reporter: &mut ErrorReporter) {
    for stmt in stmts.iter() {
        if let Err(e) = declare_stmt(stmt, ctx) {
            error_reporter.add_error(e);
        }
    }
}

fn declare_stmt(stmt: &Stmt, ctx: &mut AnalyzerCtx) -> Result<(), CompilerError> {
    match stmt.kind() {
        StmtKind::AngDapat { .. } => declare_angdapat(stmt, ctx),
        StmtKind::Paraan { .. } => declare_paraan(stmt, ctx),
        _ => Ok(()),
    }
}

fn declare_angdapat(stmt: &Stmt, ctx: &mut AnalyzerCtx) -> Result<(), CompilerError> {
    let StmtKind::AngDapat {
        is_mut, ident, ty, ..
    } = stmt.kind()
    else {
        unreachable!()
    };

    // TODO: Remove later
    if let TolType::Unknown = ty {
        panic!("Left hand side of an `ang` or `dapat` statement can't be inferred for now");
    }

    let kind = SymbolKind::Var {
        is_mut: *is_mut,
        ty: ty.to_owned(),
    };
    ctx.declare_symbol(ident.lexeme(), kind, ident.span())?;

    Ok(())
}

fn declare_paraan(stmt: &Stmt, ctx: &mut AnalyzerCtx) -> Result<(), CompilerError> {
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
        params: params.clone(),
    };
    ctx.declare_symbol(ident.lexeme(), kind, ident.span())?;

    Ok(())
}
