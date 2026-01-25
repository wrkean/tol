use crate::compiler::error::CompilerError;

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
}
