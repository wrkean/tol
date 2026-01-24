use clap::Parser;

use crate::compiler::{Compiler, compiler_config::Config};

mod common;
mod compiler;
mod parser;
mod token;

fn main() {
    let config = Config::parse();
    let mut compiler = Compiler::new(config);
    compiler.compile();
}
