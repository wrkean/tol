use crate::{
    lexer::token::{Span, Token},
    parser::ast::{expr::Expr, stmt::Stmt},
    toltype::TolType,
};

pub mod expr;
pub mod stmt;

pub type Ast = Vec<Stmt>;

#[derive(Debug, Clone)]
pub struct Param {
    ident: Token,
    ty: TolType,
    span: Span,
}

impl Param {
    pub fn new(ident: Token, ty: TolType, span: Span) -> Self {
        Self { ident, ty, span }
    }

    pub fn ident(&self) -> &Token {
        &self.ident
    }

    pub fn ty(&self) -> &TolType {
        &self.ty
    }

    pub fn ty_mut(&mut self) -> &mut TolType {
        &mut self.ty
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }

    pub fn span_ref(&self) -> &Span {
        &self.span
    }
}

#[derive(Debug)]
pub struct KungBranch {
    cond: Option<Expr>,
    block: Stmt,
    span: Span,
}

impl KungBranch {
    pub fn new(cond: Option<Expr>, block: Stmt, span: Span) -> Self {
        Self { cond, block, span }
    }

    pub fn cond(&self) -> Option<&Expr> {
        self.cond.as_ref()
    }

    pub fn block(&self) -> &Stmt {
        &self.block
    }

    pub fn span_ref(&self) -> &Span {
        &self.span
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }

    pub fn block_mut(&mut self) -> &mut Stmt {
        &mut self.block
    }

    pub fn cond_mut(&mut self) -> &mut Option<Expr> {
        &mut self.cond
    }
}
