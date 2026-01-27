use crate::{
    lexer::token::{Span, Token},
    parser::ast::{Param, expr::Expr},
    toltype::TolType,
};

#[derive(Debug)]
pub struct Stmt {
    kind: StmtKind,
    span: Span,
}

impl Stmt {
    pub fn new(kind: StmtKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub fn kind(&self) -> &StmtKind {
        &self.kind
    }

    pub fn kind_own(self) -> StmtKind {
        self.kind
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }

    pub fn span_ref(&self) -> &Span {
        &self.span
    }

    pub fn null(span: Span) -> Self {
        Self {
            kind: StmtKind::Null,
            span,
        }
    }
}

#[derive(Debug)]
pub enum StmtKind {
    /// `ang`/`dapat` statements
    NameDecl {
        is_mut: bool,
        ident: Token,
        ty: Option<TolType>,
        rhs: Expr,
    },
    /// `paraan` statements
    FnDecl {
        ident: Token,
        params: Vec<Param>,
        return_ty: TolType,
        block: Vec<Stmt>,
    },
    Block {
        stmts: Vec<Stmt>,
    },

    Null,
}
