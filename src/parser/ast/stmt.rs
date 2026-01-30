use crate::{
    lexer::token::{Span, Token},
    parser::ast::{KungBranch, Param, expr::Expr},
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

    pub fn kind_mut(&mut self) -> &mut StmtKind {
        &mut self.kind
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
    AngDapat {
        is_mut: bool,
        ident: Token,
        ty: TolType,
        rhs: Expr,
    },
    Paraan {
        ident: Token,
        params: Vec<Param>,
        return_ty: TolType,
        block: Box<Stmt>,
    },
    Habang {
        cond: Expr,
        block: Box<Stmt>,
    },
    Block {
        stmts: Vec<Stmt>,
    },
    Kung {
        branches: Vec<KungBranch>,
    },
    Ibalik {
        rhs: Option<Expr>,
    },
    Para {
        bind: Token,
        iter: Expr,
        block: Box<Stmt>,
    },

    Null,
}
