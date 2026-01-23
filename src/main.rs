use clap::Parser;

use crate::compiler::compiler_config::Config;

mod common;
mod compiler;

fn main() {
    Config::parse();
}
