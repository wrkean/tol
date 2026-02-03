#![allow(dead_code, unused)]

use clap::Parser;

use crate::compiler::{compiler_config::Config, driver};

mod codegen;
mod common;
mod compiler;
mod lexer;
mod parser;
mod semantic_analysis;
mod toltype;

fn main() {
    let config = Config::parse();

    if let Err(e) = driver::run_compiler(config) {
        eprintln!("{:?}", miette::Report::new(e))
    }
}
