use crate::{lexer::token::Span, parser::ast::Param, toltype::TolType};

#[derive(Debug, Clone)]
pub struct Symbol {
    name: String,
    kind: SymbolKind,
    relevant_span: Span,
}

impl Symbol {
    pub fn new(name: String, kind: SymbolKind, relevant_span: Span) -> Self {
        Self {
            name,
            kind,
            relevant_span,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> &SymbolKind {
        &self.kind
    }

    pub fn span_ref(&self) -> &Span {
        &self.relevant_span
    }

    pub fn span(&self) -> Span {
        self.relevant_span.clone()
    }
}

#[derive(Debug, Clone)]
pub enum SymbolKind {
    Var { is_mut: bool, ty: TolType },
    Fn { ret_ty: TolType, params: Vec<Param> },
}

impl SymbolKind {
    pub fn ty(&self) -> &TolType {
        match self {
            SymbolKind::Var { ty, .. } => ty,
            // TODO: Later, this should return a type `paraan(T) R`
            SymbolKind::Fn { .. } => panic!("Cannot get type of a function symbol"),
        }
    }
}
