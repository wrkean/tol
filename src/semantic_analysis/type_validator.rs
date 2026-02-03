use crate::{
    compiler::contexts::GlobalCompilerCtx,
    parser::ast::{
        Ast,
        stmt::{Stmt, StmtKind},
    },
    semantic_analysis::AnalyzerCtx,
    toltype::TolType,
};

pub fn validate_types_in_ast(
    ast: &mut Ast,
    ctx: &mut AnalyzerCtx,
    global_ctx: &mut GlobalCompilerCtx,
) {
    for stmt in ast {
        validate_stmt_types(stmt, ctx, global_ctx);
    }
}

fn validate_stmt_types(stmt: &mut Stmt, ctx: &mut AnalyzerCtx, global_ctx: &mut GlobalCompilerCtx) {
    match stmt.kind_mut() {
        StmtKind::AngDapat { ty, .. } => validate_type(ty, ctx, global_ctx),
        StmtKind::Paraan {
            params,
            return_ty,
            block,
            ..
        } => {
            for param in params {
                validate_type(param.ty_mut(), ctx, global_ctx);
            }

            validate_type(return_ty, ctx, global_ctx);
            validate_stmt_types(block, ctx, global_ctx);
        }
        StmtKind::Habang { block, .. } => validate_stmt_types(block, ctx, global_ctx),
        StmtKind::Block { stmts } => {
            for stmt in stmts {
                validate_stmt_types(stmt, ctx, global_ctx);
            }
        }
        StmtKind::Kung { branches } => {
            for branch in branches {
                validate_stmt_types(branch.block_mut(), ctx, global_ctx);
            }
        }
        StmtKind::Para { block, .. } => validate_stmt_types(block, ctx, global_ctx),
        StmtKind::Null | StmtKind::Ibalik { .. } => {}
    }
}

fn validate_type(ty: &mut TolType, ctx: &mut AnalyzerCtx, global_ctx: &mut GlobalCompilerCtx) {
    match ty {
        // TODO: UPDATE once composite types are implemented
        TolType::UnknownIdentifier(s) => todo!("{s}"),
        TolType::Array { inner, .. } => {
            validate_type(inner, ctx, global_ctx);
        }
        TolType::Slice { inner } => {
            validate_type(inner, ctx, global_ctx);
            declare_slice_type(ty.clone(), global_ctx);
        }
        _ => {}
    }
}

fn declare_slice_type(array_ty: TolType, global_ctx: &mut GlobalCompilerCtx) {
    match array_ty {
        TolType::Slice { inner } => {
            declare_slice_type(*inner.clone(), global_ctx);
            global_ctx.add_new_slice_type(*inner);
        }
        _ => global_ctx.add_new_slice_type(array_ty),
    }
}
