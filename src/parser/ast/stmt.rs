use crate::{
    lexer::token::{Span, Token},
    parser::ast::expr::Expr,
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

    pub fn span(&self) -> Span {
        self.span.clone()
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
    NameDecl {
        is_mut: bool,
        ident: Token,
        ty: Option<TolType>,
        rhs: Expr,
    },

    Null,
}
