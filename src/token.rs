use std::ops::Range;

pub type Span = Range<usize>;

pub struct Token {
    lexeme: String,
    span: Span,
    kind: TokenKind,
}

pub enum TokenKind {}
