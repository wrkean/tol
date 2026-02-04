use crate::{
    lexer::token::{Span, Token},
    toltype::TolType,
};

#[derive(Debug)]
pub struct Expr {
    kind: ExprKind,
    span: Span,
    ty: TolType,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self {
            kind,
            span,
            ty: TolType::Unknown,
        }
    }

    pub fn kind(&self) -> &ExprKind {
        &self.kind
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }

    pub fn span_ref(&self) -> &Span {
        &self.span
    }

    pub fn is_lvalue(&self) -> bool {
        matches!(self.kind, ExprKind::Identifier(_))
    }

    pub fn is_callable(&self) -> bool {
        matches!(self.kind, ExprKind::Identifier(_))
    }

    pub fn kind_mut(&mut self) -> &mut ExprKind {
        &mut self.kind
    }

    pub fn set_ty(&mut self, ty: TolType) {
        self.ty = ty;
    }

    pub fn ty(&self) -> &TolType {
        &self.ty
    }
}

#[derive(Debug)]
pub enum ExprKind {
    Integer(String),
    Float(String),
    Identifier(String),
    Char(String),
    Boolean(String),
    ArrayLit(Vec<Expr>),
    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
    FnCall {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    Unary {
        op: Token,
        rhs: Box<Expr>,
    },
}
