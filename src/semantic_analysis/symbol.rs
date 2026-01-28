use crate::{lexer::token::Span, toltype::TolType};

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

pub enum SymbolKind {
    Var {
        is_mut: bool,
        ty: TolType,
    },
    Fn {
        ret_ty: TolType,
        params: Vec<TolType>,
    },
}
