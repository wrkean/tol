use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

use crate::{
    codegen::{CodegenCtx, GenC},
    compiler::error::ErrorReporter,
    parser::ast::{
        Ast,
        stmt::{Stmt, StmtKind},
    },
};

pub struct CodeGenerator<'ast> {
    out: BufWriter<File>,
    ctx: CodegenCtx,
    ast: &'ast Ast,
}

impl<'ast> CodeGenerator<'ast> {
    pub fn new(ast: &'ast Ast, output_file: File) -> Self {
        Self {
            out: BufWriter::new(output_file),
            ctx: CodegenCtx::new(),
            ast,
        }
    }

    pub fn generate(&mut self, error_reporter: &mut ErrorReporter) {
        let mut ctx = CodegenCtx::new();

        self.generate_needed_includes().unwrap_or_else(|e| {
            error_reporter.add_error(e.into());
        });

        writeln!(self.out).unwrap_or_else(|e| {
            error_reporter.add_error(e.into());
        });

        // Generate forward declarations of functions
        for stmt in self.ast {
            self.gen_c_fn_header(stmt).unwrap_or_else(|e| {
                error_reporter.add_error(e.into());
            });
        }

        writeln!(self.out).unwrap_or_else(|e| {
            error_reporter.add_error(e.into());
        });

        for stmt in self.ast {
            stmt.gen_c(&mut self.out, &mut ctx).unwrap_or_else(|e| {
                error_reporter.add_error(e.into());
            });
        }
    }

    // Generate function header. Does not do anyting if self.kind() is not StmtKind::Paraan
    fn gen_c_fn_header(&mut self, paraan: &Stmt) -> io::Result<()> {
        if let StmtKind::Paraan {
            ident,
            params,
            return_ty,
            ..
        } = paraan.kind()
        {
            let out = &mut self.out;
            let ctx = &mut self.ctx;
            return_ty.gen_c(out, ctx)?;
            write!(out, " {}(", ident.lexeme())?;
            for (i, param) in params.iter().enumerate() {
                let is_at_last = i == params.len() - 1;
                param.ty().gen_c(out, ctx)?;
                if !is_at_last {
                    write!(out, ", ")?;
                }
            }
            writeln!(out, ");")?;
        }

        Ok(())
    }

    fn generate_needed_includes(&mut self) -> io::Result<()> {
        let out = &mut self.out;

        writeln!(out, "#include <stdint.h>")?;
        writeln!(out, "#include <stdbool.h>")?;

        Ok(())
    }
}
