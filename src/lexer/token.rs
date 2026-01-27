use std::ops::Range;

use derive_macro::TolTokenKind;

pub type Span = Range<usize>;

#[derive(Debug, Clone)]
pub struct Token {
    lexeme: String,
    kind: TokenKind,
    span: Span,
}

impl Token {
    pub fn new(lexeme: String, kind: TokenKind, span: Span) -> Self {
        Self { lexeme, kind, span }
    }

    pub fn error(span: Span) -> Self {
        Self {
            lexeme: "<ERROR>".to_string(),
            kind: TokenKind::Error,
            span,
        }
    }

    pub fn lexeme(&self) -> &str {
        &self.lexeme
    }

    pub fn kind(&self) -> &TokenKind {
        &self.kind
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }

    pub fn span_ref(&self) -> &Span {
        &self.span
    }
}

#[derive(Debug, Clone, PartialEq, TolTokenKind)]
pub enum TokenKind {
    #[stmt_starter]
    #[keyword]
    Ang,
    #[stmt_starter]
    #[keyword]
    Dapat,
    #[stmt_starter]
    #[keyword]
    Paraan,
    #[stmt_starter]
    #[keyword]
    Habang,
    #[stmt_starter]
    #[keyword]
    Kung,
    #[stmt_starter]
    #[keyword]
    Ibalik,
    #[stmt_starter]
    #[keyword]
    Para,

    #[keyword]
    Kungdi,
    #[keyword]
    Hinto,
    #[keyword]
    Tama,
    #[keyword]
    Mali,
    #[keyword]
    Sa,
    #[keyword]
    Na,
    #[keyword]
    Hindi,

    #[semicolon_inferrable]
    RBracket,
    #[semicolon_inferrable]
    RParen,

    LParen,
    LBrace,
    RBrace,
    LBracket,
    Semicolon,

    #[operator(5, left)]
    Plus,
    PlusEqual,
    Minus,
    MinusEqual,
    Star,
    StarEqual,
    Slash,
    SlashEqual,
    Equal,
    EqualEqual,
    Bang,
    BangEqual,
    Less,
    Great,
    LessEqual,
    GreatEqual,
    Amper,
    AmperAmper,
    Pipe,
    PipePipe,

    // Literals
    #[semicolon_inferrable]
    Integer,
    #[semicolon_inferrable]
    Float,
    #[semicolon_inferrable]
    String,
    #[semicolon_inferrable]
    CharLiteral,
    #[semicolon_inferrable]
    Identifier,
    #[semicolon_inferrable]
    Binary,
    #[semicolon_inferrable]
    Hexa,
    #[semicolon_inferrable]
    Octa,

    // Others
    Colon,
    Comma,
    ThinArrow,
    FatArrow,

    // Primitives
    #[keyword]
    I8,
    #[keyword]
    I16,
    #[keyword]
    I32,
    #[keyword]
    I64,
    #[keyword]
    ISize,
    #[keyword]
    U8,
    #[keyword]
    U16,
    #[keyword]
    U32,
    #[keyword]
    U64,
    #[keyword]
    USize,
    #[keyword]
    F32,
    #[keyword]
    F64,
    #[keyword]
    Bool,
    #[keyword]
    Char,

    // Special
    Error,
    Eof,
}

/// Used by the derive macro
/// WARN: DO NOT REMOVE
#[allow(unused)]
pub enum Associativity {
    Left,
    Right,
}

/// A marker trait for derive macro
#[allow(unused)]
trait TolTokenKind {}
