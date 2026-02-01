use clap::Parser;

use crate::compiler::{Compiler, compiler_config::Config};

mod codegen;
mod common;
mod compiler;
mod lexer;
mod parser;
mod semantic_analysis;
mod toltype;

fn main() {
    let config = Config::parse();
    let mut compiler = Compiler::new(config);
    compiler.compile();
}
