use crate::{
    parser::ast::{
        Ast,
        stmt::{Stmt, StmtKind},
    },
    semantic_analysis::AnalyzerCtx,
    toltype::TolType,
};

pub fn validate_types_in_ast(ast: &mut Ast, ctx: &mut AnalyzerCtx) {
    for stmt in ast {
        validate_stmt_types(stmt, ctx);
    }
}

fn validate_stmt_types(stmt: &mut Stmt, ctx: &mut AnalyzerCtx) {
    match stmt.kind_mut() {
        StmtKind::AngDapat { ty, .. } => validate_type(ty, ctx),
        StmtKind::Paraan {
            params,
            return_ty,
            block,
            ..
        } => {
            for param in params {
                validate_type(param.ty_mut(), ctx);
            }

            validate_type(return_ty, ctx);
            validate_stmt_types(block, ctx);
        }
        StmtKind::Habang { block, .. } => validate_stmt_types(block, ctx),
        StmtKind::Block { stmts } => {
            for stmt in stmts {
                validate_stmt_types(stmt, ctx);
            }
        }
        StmtKind::Kung { branches } => {
            for branch in branches {
                validate_stmt_types(branch.block_mut(), ctx);
            }
        }
        StmtKind::Para { block, .. } => validate_stmt_types(block, ctx),
        StmtKind::Null | StmtKind::Ibalik { .. } => {}
    }
}

#[allow(clippy::single_match)]
fn validate_type(ty: &mut TolType, ctx: &mut AnalyzerCtx) {
    match ty {
        // TODO: UPDATE once composite types are implemented
        TolType::UnknownIdentifier(s) => todo!("{s}"),
        _ => {}
    }
}
