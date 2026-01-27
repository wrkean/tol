use crate::{compiler::error::CompilerError, lexer::token::TokenKind};

#[derive(Debug, Clone, PartialEq)]
pub enum TolType {
    // Unsigned integers
    U8,
    U16,
    U32,
    U64,
    USize,

    // Signed integers
    I8,
    I16,
    I32,
    I64,
    ISize,

    F32,
    F64,

    Byte,
    Char,
    Bool,

    // Composites
    UnknownIdentifier(String),

    // Special
    Void,
    UnsizedInteger,
    UnsizedFloat,
    Unknown,
    Error,
}

impl TolType {
    pub fn from_suffix(suffix: &str, suffix_start: usize) -> Result<TolType, CompilerError> {
        let suffix_span = suffix_start..suffix_start + suffix.len();
        match suffix {
            "u8" => Ok(TolType::U8),
            "u16" => Ok(TolType::U16),
            "u32" => Ok(TolType::U32),
            "u64" => Ok(TolType::U64),
            "usize" => Ok(TolType::USize),
            "i8" => Ok(TolType::I8),
            "i16" => Ok(TolType::I16),
            "i32" => Ok(TolType::I32),
            "i64" => Ok(TolType::I64),
            "isize" => Ok(TolType::ISize),
            "f32" => Ok(TolType::F32),
            "f64" => Ok(TolType::F64),
            _ => Err(CompilerError::InvalidSuffix {
                span: suffix_span.into(),
            }),
        }
    }

    pub fn from_primitve(tk: &TokenKind) -> Option<Self> {
        let ty = match tk {
            TokenKind::I8 => TolType::I8,
            TokenKind::I16 => TolType::I16,
            TokenKind::I32 => TolType::I32,
            TokenKind::I64 => TolType::I64,
            TokenKind::ISize => TolType::ISize,
            TokenKind::U8 => TolType::U8,
            TokenKind::U16 => TolType::U16,
            TokenKind::U32 => TolType::U32,
            TokenKind::U64 => TolType::U64,
            TokenKind::USize => TolType::USize,
            TokenKind::F32 => TolType::F32,
            TokenKind::F64 => TolType::F64,
            TokenKind::Bool => TolType::Bool,
            TokenKind::Char => TolType::Char,
            _ => return None,
        };

        Some(ty)
    }
}
