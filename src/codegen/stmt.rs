use std::io::{self, Write};

use crate::{
    codegen::{CodegenCtx, GenC},
    parser::ast::stmt::{Stmt, StmtKind},
    toltype::TolType,
};

impl<W: Write> GenC<W> for Stmt {
    fn gen_c(&self, out: &mut W, ctx: &mut CodegenCtx) -> io::Result<()> {
        match self.kind() {
            StmtKind::AngDapat {
                is_mut,
                ident,
                ty,
                rhs,
            } => {
                if !is_mut {
                    write!(out, "const ")?;
                }

                // NOTE: So many rules for ang dapat, should this be a seperate function somewhere?
                ty.gen_c(out, ctx)?;
                if let TolType::Array { inner, len } = ty {
                    write!(out, " {}[{}] = ", ident.lexeme(), len)?;
                } else {
                    write!(out, " {} = ", ident.lexeme())?;
                }

                rhs.gen_c(out, ctx)?;

                write!(out, ";")?;

                Ok(())
            }
            StmtKind::Paraan {
                ident,
                params,
                return_ty,
                block,
            } => {
                return_ty.gen_c(out, ctx)?;
                write!(out, " {}(", ident.lexeme())?;
                for (i, param) in params.iter().enumerate() {
                    let is_at_last = i == params.len() - 1;
                    param.ty().gen_c(out, ctx)?;
                    write!(out, " {}", param.ident().lexeme())?;
                    if !is_at_last {
                        write!(out, ", ")?;
                    }
                }
                write!(out, ")")?;

                writeln!(out, " {{")?;

                ctx.add_indent();
                block.gen_c(out, ctx)?;
                ctx.remove_indent();

                self.indent(out, ctx.indent)?;
                writeln!(out, "}}\n")?;

                Ok(())
            }
            StmtKind::Habang { cond, block } => {
                write!(out, "while (")?;
                cond.gen_c(out, ctx)?;

                writeln!(out, ") {{")?;

                ctx.add_indent();
                block.gen_c(out, ctx)?;
                ctx.remove_indent();

                self.indent(out, ctx.indent)?;
                write!(out, "}}")?;

                Ok(())
            }
            StmtKind::Block { stmts } => {
                for stmt in stmts {
                    self.indent(out, ctx.indent)?;
                    stmt.gen_c(out, ctx)?;
                    writeln!(out)?;
                }

                Ok(())
            }
            StmtKind::Kung { branches } => {
                for (i, branch) in branches.iter().enumerate() {
                    let is_at_first = i == 0;
                    let is_at_last = branch.cond().is_none() && i == branches.len() - 1;
                    if is_at_first {
                        write!(out, "if")?;
                    } else if !is_at_last {
                        write!(out, "else if")?;
                    } else {
                        write!(out, "else")?;
                    }

                    if let Some(cond) = branch.cond() {
                        write!(out, " (")?;
                        cond.gen_c(out, ctx)?;
                        write!(out, ")")?;
                    }

                    writeln!(out, " {{")?;

                    ctx.add_indent();
                    branch.block().gen_c(out, ctx)?;
                    ctx.remove_indent();

                    self.indent(out, ctx.indent)?;
                    write!(out, "}}")?;
                }

                writeln!(out)?;

                Ok(())
            }
            StmtKind::Ibalik { rhs } => {
                match rhs {
                    Some(ex) => {
                        write!(out, "return ")?;
                        ex.gen_c(out, ctx)?;
                        write!(out, ";")?;
                    }
                    None => {
                        write!(out, "return;")?;
                    }
                }

                Ok(())
            }
            StmtKind::Para { bind, iter, block } => todo!(),
            StmtKind::Null => Ok(()),
        }
    }
}
