use std::{cmp::Ordering, fmt};

use crate::{
    compiler::error::CompilerError,
    lexer::token::{Token, TokenKind},
};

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
    Array { inner: Box<TolType>, len: usize },
    Slice { inner: Box<TolType> },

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

    pub fn coerce(&self, other: &Self) -> Option<TolType> {
        use TolType::*;

        if self == other {
            return Some(self.clone());
        }

        match (self, other) {
            // signed ints
            (I8, I16) | (I16, I8) => Some(I16),
            (I8, I32) | (I32, I8) => Some(I32),
            (I8, I64) | (I64, I8) => Some(I64),
            (I16, I32) | (I32, I16) => Some(I32),
            (I16, I64) | (I64, I16) => Some(I64),
            (I32, I64) | (I64, I32) => Some(I64),

            // unsigned ints
            (U8, U16) | (U16, U8) => Some(U16),
            (U8, U32) | (U32, U8) => Some(U32),
            (U8, U64) | (U64, U8) => Some(U64),
            (U16, U32) | (U32, U16) => Some(U32),
            (U16, U64) | (U64, U16) => Some(U64),
            (U32, U64) | (U64, U32) => Some(U64),

            (F32, F64) | (F64, F32) => Some(F64),

            // unsized integer
            (I8, UnsizedInteger) | (UnsizedInteger, I8) => Some(I8),
            (I16, UnsizedInteger) | (UnsizedInteger, I16) => Some(I16),
            (I32, UnsizedInteger) | (UnsizedInteger, I32) => Some(I32),
            (I64, UnsizedInteger) | (UnsizedInteger, I64) => Some(I64),
            (ISize, UnsizedInteger) | (UnsizedInteger, ISize) => Some(ISize),
            (U8, UnsizedInteger) | (UnsizedInteger, U8) => Some(U8),
            (U16, UnsizedInteger) | (UnsizedInteger, U16) => Some(U16),
            (U32, UnsizedInteger) | (UnsizedInteger, U32) => Some(U32),
            (U64, UnsizedInteger) | (UnsizedInteger, U64) => Some(U64),
            (USize, UnsizedInteger) | (UnsizedInteger, USize) => Some(USize),

            // unsized float
            (F32, UnsizedFloat) | (UnsizedFloat, F32) => Some(F32),
            (F64, UnsizedFloat) | (UnsizedFloat, F64) => Some(F64),

            // Arrays and slices
            (
                Array {
                    inner: in1,
                    len: l1,
                },
                Array {
                    inner: in2,
                    len: l2,
                },
            ) => match l1.cmp(l2) {
                Ordering::Less => None,
                Ordering::Equal | Ordering::Greater => in1.coerce(in2).map(|t| Array {
                    inner: Box::new(t),
                    len: *l1,
                }),
            },
            (Array { .. }, Slice { .. }) => None,
            (Slice { inner: in_slc }, Array { inner: in_arr, .. }) => {
                in_slc.coerce(in_arr).map(|t| Slice { inner: Box::new(t) })
            }
            _ => None,
        }
    }

    pub fn coerce_mut(&mut self, other: &mut Self) -> bool {
        use TolType::*;

        if self == other {
            return true;
        }

        match (&mut *self, &mut *other) {
            // signed ints
            (I8, I16) | (I16, I8) => {
                *self = TolType::I16;
                *other = TolType::I16;
                true
            }
            (I8, I32) | (I32, I8) => {
                *self = TolType::I32;
                *other = TolType::I32;
                true
            }
            (I8, I64) | (I64, I8) => {
                *self = TolType::I64;
                *other = TolType::I64;
                true
            }
            (I16, I32) | (I32, I16) => {
                *self = TolType::I32;
                *other = TolType::I32;
                true
            }
            (I16, I64) | (I64, I16) => {
                *self = TolType::I64;
                *other = TolType::I64;
                true
            }
            (I32, I64) | (I64, I32) => {
                *self = TolType::I64;
                *other = TolType::I64;
                true
            }

            // unsigned ints
            (U8, U16) | (U16, U8) => {
                *self = TolType::U16;
                *other = TolType::U16;
                true
            }
            (U8, U32) | (U32, U8) => {
                *self = TolType::U32;
                *other = TolType::U32;
                true
            }
            (U8, U64) | (U64, U8) => {
                *self = TolType::U64;
                *other = TolType::U64;
                true
            }
            (U16, U32) | (U32, U16) => {
                *self = TolType::U32;
                *other = TolType::U32;
                true
            }
            (U16, U64) | (U64, U16) => {
                *self = TolType::U64;
                *other = TolType::U64;
                true
            }
            (U32, U64) | (U64, U32) => {
                *self = TolType::U64;
                *other = TolType::U64;
                true
            }

            (F32, F64) | (F64, F32) => {
                *self = TolType::F64;
                *other = TolType::F64;
                true
            }

            // unsized integer
            (I8, UnsizedInteger) | (UnsizedInteger, I8) => {
                *self = TolType::I8;
                *other = TolType::I8;
                true
            }
            (I16, UnsizedInteger) | (UnsizedInteger, I16) => {
                *self = TolType::I16;
                *other = TolType::I16;
                true
            }
            (I32, UnsizedInteger) | (UnsizedInteger, I32) => {
                *self = TolType::I32;
                *other = TolType::I32;
                true
            }
            (I64, UnsizedInteger) | (UnsizedInteger, I64) => {
                *self = TolType::I64;
                *other = TolType::I64;
                true
            }
            (ISize, UnsizedInteger) | (UnsizedInteger, ISize) => {
                *self = TolType::ISize;
                *other = TolType::ISize;
                true
            }
            (U8, UnsizedInteger) | (UnsizedInteger, U8) => {
                *self = TolType::ISize;
                *other = TolType::U8;
                true
            }
            (U16, UnsizedInteger) | (UnsizedInteger, U16) => {
                *self = TolType::U16;
                *other = TolType::U16;
                true
            }
            (U32, UnsizedInteger) | (UnsizedInteger, U32) => {
                *self = TolType::U32;
                *other = TolType::U32;
                true
            }
            (U64, UnsizedInteger) | (UnsizedInteger, U64) => {
                *self = TolType::U64;
                *other = TolType::U64;
                true
            }
            (USize, UnsizedInteger) | (UnsizedInteger, USize) => {
                *self = TolType::USize;
                *other = TolType::USize;
                true
            }

            // unsized float
            (F32, UnsizedFloat) | (UnsizedFloat, F32) => {
                *self = TolType::F32;
                *other = TolType::F32;
                true
            }
            (F64, UnsizedFloat) | (UnsizedFloat, F64) => {
                *self = TolType::F64;
                *other = TolType::F64;
                true
            }

            // Arrays and slices
            (
                Array {
                    inner: in1,
                    len: l1,
                },
                Array {
                    inner: in2,
                    len: l2,
                },
            ) => match l1.cmp(&l2) {
                Ordering::Less => false,
                Ordering::Equal | Ordering::Greater => {
                    *l2 = *l1;
                    in1.coerce_mut(in2)
                }
            },
            (Slice { inner: in1 }, Slice { inner: in2 }) => in1.coerce_mut(in2),
            (Array { .. }, Slice { .. }) => false,
            (Slice { inner: in_slc }, Array { inner: in_arr, .. }) => in_slc.coerce_mut(in_arr),
            _ => false,
        }
    }

    pub fn is_numeric(&self) -> bool {
        self.is_integer() || self.is_float()
    }

    pub fn is_integer(&self) -> bool {
        use TolType::*;

        matches!(
            self,
            I8 | I16 | I32 | I64 | ISize | U8 | U16 | U32 | U64 | USize | UnsizedInteger
        )
    }

    pub fn is_float(&self) -> bool {
        use TolType::*;

        matches!(self, F32 | F64 | UnsizedFloat)
    }
}

impl fmt::Display for TolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TolType::U8 => write!(f, "u8"),
            TolType::U16 => write!(f, "u16"),
            TolType::U32 => write!(f, "u32"),
            TolType::U64 => write!(f, "u64"),
            TolType::USize => write!(f, "usize"),
            TolType::I8 => write!(f, "i8"),
            TolType::I16 => write!(f, "i16"),
            TolType::I32 => write!(f, "i32"),
            TolType::I64 => write!(f, "i64"),
            TolType::ISize => write!(f, "isize"),
            TolType::F32 => write!(f, "f32"),
            TolType::F64 => write!(f, "f64"),
            TolType::Byte => write!(f, "byte"),
            TolType::Char => write!(f, "char"),
            TolType::Bool => write!(f, "bool"),
            TolType::UnsizedInteger => write!(f, "UnsizedInteger"),
            TolType::UnsizedFloat => write!(f, "UnsizedFloat"),
            TolType::Void => write!(f, "void"),
            TolType::UnknownIdentifier(s) => write!(f, "{s}"),
            TolType::Unknown => write!(f, "<Unknown>"),
            TolType::Array { inner, len } => write!(f, "[{}]{}", len, inner),
            TolType::Slice { inner } => write!(f, "[]{}", inner),
            TolType::Error => unreachable!(),
        }
    }
}
