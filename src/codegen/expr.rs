use std::io::{self, Write};

use crate::{
    codegen::{CodegenCtx, GenC},
    parser::ast::expr::{Expr, ExprKind},
    toltype::TolType,
};

impl<W: Write> GenC<W> for Expr {
    fn gen_c(&self, out: &mut W, ctx: &mut CodegenCtx) -> io::Result<()> {
        match self.kind() {
            ExprKind::Integer(s)
            | ExprKind::Float(s)
            | ExprKind::Identifier(s)
            | ExprKind::Char(s)
            | ExprKind::Boolean(s) => write!(out, "{s}"),
            ExprKind::Binary { left, op, right } => {
                write!(out, "(")?;
                left.gen_c(out, ctx)?;
                write!(out, " {} ", op.lexeme())?;
                right.gen_c(out, ctx)?;
                write!(out, ")")?;

                Ok(())
            }
            ExprKind::FnCall { callee, args } => {
                write!(out, "(")?;
                callee.gen_c(out, ctx)?;
                write!(out, "(")?;
                for (i, arg) in args.iter().enumerate() {
                    let is_at_last = i == args.len() - 1;
                    arg.gen_c(out, ctx)?;
                    if !is_at_last {
                        write!(out, ", ")?;
                    }
                }
                write!(out, ")")?;
                write!(out, ")")?;

                Ok(())
            }
            ExprKind::ArrayLit(exprs) => {
                // write!(out, "(")?;
                // if let TolType::Array { inner, len } = self.ty() {
                //     inner.gen_c(out, ctx)?;
                //     write!(out, "[{}])", len)?;
                // } else {
                //     unreachable!()
                // }
                // write!(out, "{{")?;
                // for (i, ex) in exprs.iter().enumerate() {
                //     ex.gen_c(out, ctx)?;
                //
                //     if i != exprs.len() - 1 {
                //         write!(out, ", ")?;
                //     }
                // }
                // write!(out, "}}")
                Ok(())
            }
            ExprKind::Unary { op, rhs } => {
                write!(out, "({}", op.lexeme());
                rhs.gen_c(out, ctx)?;
                write!(out, ")")?;

                Ok(())
            }
        }
    }
}
