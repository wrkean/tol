use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Config {
    #[command(subcommand)]
    pub subcommand: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create a new tol project
    #[command(about = "Gumawa ng bagong proyekto")]
    Bago { path: PathBuf },

    /// Initializes current directory as a new tol project
    #[command(about = "Gawin bilang proyekto ang kasalukuyang path")]
    Gawin,
}
