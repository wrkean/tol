use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    process,
};

use crate::compiler::{
    Compiler,
    compiler_config::{Command, Config},
    error::CompilerError,
};

pub fn run_with_config(config: Config) -> Result<(), CompilerError> {
    match config.subcommand {
        Command::Bago { path } => handle_bago(&path),
        Command::Gawin => todo!(),
        Command::Andarin { path } => handle_andarin(path.as_deref()),
    }
}

pub fn handle_bago(path: &Path) -> Result<(), CompilerError> {
    ensure_git_exists()?;
    fs::create_dir(path)?; // Create tol project directory
    initialize_git(path)?;

    let src_path = path.join("src");
    fs::create_dir(&src_path)?;

    let main_file_path = src_path.join("main.tol");
    let mut main_file = File::create(main_file_path)?;
    writeln!(
        main_file,
        r"paraan una() {{

}}"
    )?;

    Ok(())
}

pub fn handle_andarin(path: Option<&Path>) -> Result<(), CompilerError> {
    match path {
        Some(file) => {
            let source = fs::read_to_string(file)?;
            let mut compiler = Compiler::new(source);
            compiler.compile();

            Ok(())
        }
        None => todo!(),
    }
}

fn ensure_git_exists() -> Result<(), CompilerError> {
    let status = process::Command::new("git").arg("--version").status()?;
    if !status.success() {
        return Err(CompilerError::Other {
            message: "hindi mahanap ang `git` sa PATH".to_string(),
        });
    }

    Ok(())
}

fn initialize_git(path: &Path) -> Result<(), CompilerError> {
    let status = process::Command::new("git")
        .arg("init")
        .arg(path)
        .status()?;
    if !status.success() {
        return Err(CompilerError::Other {
            message: "hindi na-execute ang `git init`".to_string(),
        });
    }

    Ok(())
}
