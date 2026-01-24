use clap::Parser;

use crate::compiler::{compiler_config::Config, driver::run_with_config};

mod common;
mod compiler;
mod token;

fn main() {
    let config = Config::parse();

    if let Err(e) = run_with_config(config) {
        eprintln!("{:?}", miette::Report::new(e));
    }
}
