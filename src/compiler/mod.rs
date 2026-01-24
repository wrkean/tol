use std::fs;

use logos::Logos;

use crate::{
    compiler::{
        compiler_config::Config,
        error::{CompilerError, ErrorReporter},
    },
    parser::Parser,
    token::{Token, TokenKind},
};

pub mod compiler_config;
pub mod error;

pub struct CompilerCtx {
    current_source: Option<String>,
    error_reporter: ErrorReporter,
}

impl CompilerCtx {
    pub fn new() -> Self {
        Self {
            current_source: None,
            error_reporter: ErrorReporter::new(),
        }
    }

    pub fn add_error(&mut self, err: CompilerError) {
        self.error_reporter.add_error(err);
    }

    pub fn get_source(&self) -> Option<&str> {
        self.current_source.as_deref()
    }

    pub fn new_source(&mut self, new_source: String) {
        self.current_source = Some(new_source);
    }
}

pub struct Compiler {
    config: Config,
    ctx: CompilerCtx,
}

impl Compiler {
    pub fn new(config: Config) -> Self {
        Self {
            ctx: CompilerCtx::new(),
            config,
        }
    }

    pub fn compile(&mut self) {
        if let Err(e) = self.load_source_code() {
            // Early report for now
            eprintln!("{:?}", miette::Report::new(e));
            return;
        }

        let tokens = self.get_tokens_from_source();
        let parser = Parser::new(tokens, &self.ctx);
    }

    fn load_source_code(&mut self) -> Result<(), CompilerError> {
        let source_code = fs::read_to_string(&self.config.input)?;
        self.ctx.new_source(source_code);

        Ok(())
    }

    fn get_tokens_from_source(&mut self) -> Vec<Token> {
        let source = self.ctx.get_source().unwrap();
        let source_len = source.len();
        let mut tok_iter = TokenKind::lexer(source);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        while let Some(res) = tok_iter.next() {
            match res {
                Ok(t) => tokens.push(Token::new(tok_iter.slice().to_string(), t, tok_iter.span())),
                Err(e) => errors.push(e),
            }
        }
        self.ctx.error_reporter.errors_mut().extend(errors);
        tokens.push(Token::new(
            "<EOF>".to_string(),
            TokenKind::Eof,
            source_len..source_len + 1,
        ));

        tokens
    }
}
