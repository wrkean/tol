use crate::{compiler::error::ErrorReporter, lexer::token::Token};

pub struct Parser<'errep> {
    tokens: Vec<Token>,
    current: usize,
    error_reporter: &'errep mut ErrorReporter,
}

impl<'errep> Parser<'errep> {
    pub fn new(tokens: Vec<Token>, error_reporter: &'errep mut ErrorReporter) -> Self {
        Self {
            tokens,
            current: 0,
            error_reporter,
        }
    }

    pub fn parse(&mut self) {
        todo!()
    }
}
