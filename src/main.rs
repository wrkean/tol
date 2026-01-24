use std::{env, fs};

use clap::Parser;
use logos::Logos;
use miette::NamedSource;

use crate::{compiler::compiler_config::Config, token::TokenKind};

mod common;
mod compiler;
mod token;

fn main() {
    let src = env::args().collect::<Vec<_>>();
    let source = fs::read_to_string(&src[1]).unwrap();
    let mut lexer = TokenKind::lexer(&source);
    while let Some(tok) = lexer.next() {
        match tok {
            Ok(tok) => println!("{} => {:?}", lexer.slice(), tok),
            Err(e) => {
                let source = NamedSource::new("some.tol", source.clone());
                eprintln!("{:?}", miette::Report::new(e).with_source_code(source))
            }
        }
    }
    Config::parse();
}
