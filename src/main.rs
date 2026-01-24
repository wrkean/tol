use clap::Parser;

use crate::compiler::{compiler_config::Config, driver::run_with_config, error::ErrorReporter};

mod common;
mod compiler;
mod token;

fn main() {
    let config = Config::parse();
    let mut error_reporter = ErrorReporter::new();
    if let Err(e) = run_with_config(config) {
        error_reporter.add_error(e);
    }

    error_reporter.report();
}
