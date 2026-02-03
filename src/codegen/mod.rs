use std::io::{self, Write};

pub mod codegenerator;
mod expr;
mod stmt;
mod toltype;

pub struct CodegenCtx {
    indent: usize,
}

impl CodegenCtx {
    pub fn new() -> Self {
        Self { indent: 0 }
    }

    pub fn add_indent(&mut self) {
        self.indent += 4;
    }

    pub fn remove_indent(&mut self) {
        self.indent -= 4;
    }
}

pub trait GenC<W: Write> {
    fn gen_c(&self, out: &mut W, ctx: &mut CodegenCtx) -> io::Result<()>;
    fn indent(&self, out: &mut W, indent: usize) -> io::Result<()> {
        write!(out, "{}", " ".repeat(indent))
    }
}
