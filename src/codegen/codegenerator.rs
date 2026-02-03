use std::{
    fs::File,
    io::{self, BufWriter, Write},
    mem,
};

use crate::{
    codegen::{CodegenCtx, GenC},
    compiler::{TOL_SLICE_TYPE_NAME, contexts::CurrentCompilationCtx},
    parser::ast::stmt::{Stmt, StmtKind},
};

pub struct CodeGenerator<'ctx> {
    out: BufWriter<File>,
    ctx: CodegenCtx,
    current_ctx: &'ctx mut CurrentCompilationCtx,
}

impl<'ctx> CodeGenerator<'ctx> {
    pub fn new(current_ctx: &'ctx mut CurrentCompilationCtx, output_file: File) -> Self {
        Self {
            out: BufWriter::new(output_file),
            ctx: CodegenCtx::new(),
            current_ctx,
        }
    }

    pub fn generate(&mut self) {
        let ast = mem::take(self.current_ctx.ast_mut());

        self.generate_prelude().unwrap_or_else(|e| {
            self.current_ctx.error_reporter_mut().add_error(e.into());
        });

        writeln!(self.out).unwrap_or_else(|e| {
            self.current_ctx.error_reporter_mut().add_error(e.into());
        });

        // Generate forward declarations of functions
        for stmt in ast.iter() {
            self.gen_c_fn_header(stmt).unwrap_or_else(|e| {
                self.current_ctx.error_reporter_mut().add_error(e.into());
            });
        }

        writeln!(self.out).unwrap_or_else(|e| {
            self.current_ctx.error_reporter_mut().add_error(e.into());
        });

        for stmt in ast.iter() {
            stmt.gen_c(&mut self.out, &mut self.ctx)
                .unwrap_or_else(|e| {
                    self.current_ctx.error_reporter_mut().add_error(e.into());
                });
        }

        self.current_ctx.set_ast(ast);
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

    fn generate_prelude(&mut self) -> io::Result<()> {
        let out = &mut self.out;

        writeln!(out, "#include <stdint.h>")?;
        writeln!(out, "#include <stdbool.h>")?;

        writeln!(out)?;

        // Write slice struct declaration macro
        writeln!(
            out,
            r"#define DEFINE_TOL_SLICE(inner_ty)  \
typedef struct {}##inner_ty {{ \
    inner_ty* data; \
    size_t len; \
}} {}##inner_ty;
", // Newline intentional
            TOL_SLICE_TYPE_NAME, TOL_SLICE_TYPE_NAME
        )?;

        Ok(())
    }
}
