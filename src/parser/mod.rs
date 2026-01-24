use crate::{compiler::CompilerCtx, token::Token};

pub struct Parser<'ctx> {
    tokens: Vec<Token>,
    current: usize,
    compiler_ctx: &'ctx CompilerCtx,
}

impl<'ctx> Parser<'ctx> {
    pub fn new(tokens: Vec<Token>, compiler_ctx: &'ctx CompilerCtx) -> Self {
        Self {
            tokens,
            current: 0,
            compiler_ctx,
        }
    }

    pub fn parse(&mut self) {
        todo!()
    }
}
