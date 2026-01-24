use clap::Parser;

use crate::compiler::compiler_config::Config;

mod common;
mod compiler;
mod token;

fn main() {
    Config::parse();
}
