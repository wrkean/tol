use std::io::{self, Write};

use crate::{
    codegen::{CodegenCtx, GenC},
    compiler::TOL_SLICE_TYPE_NAME,
    toltype::TolType,
};

impl<W: Write> GenC<W> for TolType {
    fn gen_c(&self, out: &mut W, ctx: &mut CodegenCtx) -> io::Result<()> {
        match self {
            TolType::U8 => write!(out, "uint8_t"),
            TolType::U16 => write!(out, "uint16_t"),
            TolType::U32 => write!(out, "uint32_t"),
            TolType::U64 => write!(out, "uint64_t"),
            TolType::USize => write!(out, "size_t"),
            TolType::I8 => write!(out, "int8_t"),
            TolType::I16 => write!(out, "int16_t"),
            TolType::I32 => write!(out, "int32_t"),
            TolType::I64 => write!(out, "int64_t"),
            TolType::ISize => write!(out, "ptrdiff_t"),
            TolType::F32 => write!(out, "float"),
            TolType::F64 => write!(out, "double"),
            TolType::Byte => write!(out, "uint8_t"),
            TolType::Char => write!(out, "char"),
            TolType::Bool => write!(out, "bool"),
            TolType::UnknownIdentifier(s) => write!(out, "{s}"),
            TolType::Void => write!(out, "void"),
            TolType::UnsizedInteger | TolType::UnsizedFloat | TolType::Unknown | TolType::Error => {
                unreachable!()
            }
            TolType::Array { inner, .. } => inner.gen_c(out, ctx),
            TolType::Slice { inner } => {
                write!(out, "{}", TOL_SLICE_TYPE_NAME)?;
                inner.gen_c(out, ctx)
            }
        }
    }
}
