use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

use crate::{
    codegen::{CodegenCtx, GenC},
    compiler::{
        TOL_DEFAULT_C_OUTPUT_PATH, TOL_SLICE_TYPE_NAME,
        contexts::{CurrentCompilationCtx, GlobalCompilerCtx},
        error::CompilerError,
    },
    parser::ast::stmt::{Stmt, StmtKind},
};

pub struct CodeGenerator<'gctx> {
    out: BufWriter<File>,
    ctx: CodegenCtx,
    global_ctx: &'gctx GlobalCompilerCtx,
}

impl<'gctx> CodeGenerator<'gctx> {
    pub fn new(global_ctx: &'gctx GlobalCompilerCtx) -> Result<Self, CompilerError> {
        let output_path = &global_ctx.config().output;
        let output_file = match output_path {
            Some(p) => File::create(p)?,
            None => File::create(TOL_DEFAULT_C_OUTPUT_PATH)?,
        };

        Ok(Self {
            out: BufWriter::new(output_file),
            ctx: CodegenCtx::new(),
            global_ctx,
        })
    }

    /// Generate c code from all the compiled modules
    pub fn generate(&mut self) -> Result<(), CompilerError> {
        self.generate_prelude()?;

        writeln!(self.out)?;

        // Main generation loop
        for modl in self.global_ctx.module_table() {
            for stmt in modl.ast() {
                self.gen_c_fn_header(stmt)?;
            }
            writeln!(self.out)?;

            for stmt in modl.ast() {
                stmt.gen_c(&mut self.out, &mut self.ctx)?;
            }
        }

        Ok(())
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
        let ctx = &mut self.ctx;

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
}} {}##inner_ty
", // Newline intentional
            TOL_SLICE_TYPE_NAME, TOL_SLICE_TYPE_NAME
        )?;

        // Create struct declarations
        for (_, ty) in self.global_ctx.initialized_slice_types() {
            write!(out, "DEFINE_TOL_SLICE(");
            ty.gen_c(out, ctx)?;
            writeln!(out, ");")?;

            // This is a function definition for transforming an array into a slice. It looks like:
            //     TolSlice_<type> TolSlice_<type>_from_array(<type>* data, size_t len) {
            //          return (TolSlice_<type>{ .data = data, .len = len };)
            //     }
            write!(out, "{}", TOL_SLICE_TYPE_NAME);
            ty.gen_c(out, ctx)?;
            write!(out, " {}", TOL_SLICE_TYPE_NAME)?;
            ty.gen_c(out, ctx)?;
            write!(out, "_from_array(")?;
            ty.gen_c(out, ctx)?;
            writeln!(out, "* data, size_t len) {{")?;
            write!(out, "    return ({}", TOL_SLICE_TYPE_NAME)?;
            ty.gen_c(out, ctx)?;
            write!(
                out,
                r"){{.data = data, .len = len}};
}}
" // Newline intentional
            )?;
        }

        Ok(())
    }
}
