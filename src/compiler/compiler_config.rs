use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Config {
    /// The input file to compile
    #[arg(help = "Ang path ng file na icocompile")]
    pub input: PathBuf,

    /// The output path in which to emit the executable
    #[arg(
        short,
        long = "awtput",
        help = "Ang path kung saan ilalabas ang executable"
    )]
    pub output: Option<PathBuf>,

    /// The output path in which to emit c files
    #[arg(
        long = "maglabas-ng-c",
        help = "Ilabas ang C file na na-codegen sa path"
    )]
    pub emit_c_path: Option<PathBuf>,
}

// #[derive(Subcommand)]
// pub enum Command {
//     /// Create a new tol project
//     #[command(about = "Gumawa ng bagong proyekto")]
//     Bago { path: PathBuf },
//
//     /// Initializes current directory as a new tol project
//     #[command(about = "Gawin bilang proyekto ang kasalukuyang path")]
//     Gawin,
//
//     /// Runs the compiler.
//     ///
//     /// If a file is given, runs that current file. If not, searches for the
//     /// main.tol file in the current project directory. Would cause problems if executed without a
//     /// given file outside a project directory
//     #[command(
//         about = "Paandarin ang compiler",
//         long_about = r"Paandarin ang compiler. Kung may file na naibigay ay ito ang icocompile.
// Kung wala naman ay icocompile nito ang main.tol na file sa kasalukuyang proyekto. Nagsasanhi ng problema kung ini-execute
// na walang binigay na file sa labas ng isang proyekto"
//     )]
//     Andarin { path: Option<PathBuf> },
// }
