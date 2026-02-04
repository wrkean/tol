pub mod ast;

use std::mem;

use crate::{
    compiler::{contexts::CurrentCompilationCtx, error::CompilerError},
    lexer::token::{Associativity, Token, TokenKind},
    parser::ast::{
        KungBranch, Param,
        expr::{Expr, ExprKind},
        stmt::{Stmt, StmtKind},
    },
    toltype::TolType,
    unreachable_bug,
};

/// Consumes anything that matches the pattern. Ok(t) if matched, Err(e) if not matched.
///
/// `($parser:expr, $expected:expr, $help:expr, $pattern:pat $(if $guard:expr)? $(,)?)`
macro_rules! consume_any {
    ($parser:expr, $expected:expr, $help:expr, $pattern:pat $(if $guard:expr)? $(,)?) => {{
        let token_span = $parser.peek().span();
        match $parser.peek().kind() {
            $pattern $(if $guard)? => {
                Ok($parser.advance())
            },
            _ => Err(CompilerError::UnexpectedToken {
                expected: $expected.to_string(),
                found: $parser.peek().lexeme().to_string(),
                token_span: token_span.into(),
                help: $help,
            })
        }
    }};
}

/// Consumes a comma if it existed or the delimiter
///
/// ($parser:expr, $delimiter_kind:expr, $expected:expr)
macro_rules! consume_delimiter_or_optional_comma {
    ($parser:expr, $delimiter_kind:expr, $expected:expr) => {
        if $parser.peek().kind() == &TokenKind::Comma {
            $parser.advance();
        } else if $parser.peek().kind() != &$delimiter_kind {
            return Err(CompilerError::UnexpectedToken {
                expected: $expected.to_string(),
                found: $parser.peek().lexeme().to_string(),
                token_span: $parser.peek().span().into(),
                help: None,
            });
        }
    };
}

pub struct Parser<'ctx> {
    ctx: &'ctx mut CurrentCompilationCtx,
    current: usize,
}

impl<'ctx> Parser<'ctx> {
    pub fn new(ctx: &'ctx mut CurrentCompilationCtx) -> Self {
        Self { ctx, current: 0 }
    }

    pub fn parse(&mut self) {
        let mut ast = mem::take(self.ctx.ast_mut());
        while !self.is_at_end() {
            match self.parse_stmt() {
                Ok(s) => ast.push(s),
                Err(e) => {
                    self.ctx.error_reporter_mut().add_error(e);
                    self.synchronize();
                }
            }
        }

        self.ctx.set_ast(ast);
    }

    fn parse_stmt(&mut self) -> Result<Stmt, CompilerError> {
        dbg!(self.peek().kind());
        match self.peek().kind() {
            TokenKind::Ang | TokenKind::Dapat => self.parse_name_decl(),
            TokenKind::Paraan => self.parse_paraan(),
            TokenKind::Habang => self.parse_habang(),
            TokenKind::Kung => self.parse_kung(),
            TokenKind::Ibalik => self.parse_ibalik(),
            TokenKind::Para => self.parse_para(),
            TokenKind::Semicolon => Ok(Stmt::null(self.advance().span())),
            _ => {
                let found = self.advance();
                Err(CompilerError::InvalidStartOfStatement {
                    found_span: found.span().into(),
                })
            }
        }
    }

    fn parse_name_decl(&mut self) -> Result<Stmt, CompilerError> {
        let start_tok = consume_any!(
            self,
            "`ang` o `dapat`",
            None,
            TokenKind::Ang | TokenKind::Dapat
        )?;
        let start = start_tok.span_ref().start;
        let is_mut = matches!(start_tok.kind(), TokenKind::Ang);

        let ident = self
            .consume(
                TokenKind::Identifier,
                "pangalan pagkatapos ng `ang` o `dapat`",
                None,
            )?
            .clone();
        let ty = if self.peek().kind() == &TokenKind::Na {
            self.advance();
            self.parse_type()?
        } else {
            TolType::Unknown
        };
        self.consume(TokenKind::Equal, "`=`", None)?;
        let rhs = self.parse_expression(0)?;
        let end = self
            .consume(
                TokenKind::Semicolon,
                "`;` pagkatapos ng `ang` o `dapat` na statement",
                None,
            )?
            .span_ref()
            .end;

        Ok(Stmt::new(
            StmtKind::AngDapat {
                is_mut,
                ident,
                ty,
                rhs,
            },
            start..end,
        ))
    }

    fn parse_paraan(&mut self) -> Result<Stmt, CompilerError> {
        let start = self
            .consume(TokenKind::Paraan, "`paraan`", None)?
            .span_ref()
            .start;

        let ident = self
            .consume(
                TokenKind::Identifier,
                "pangalan pagkatapos ng `paraan`",
                None,
            )?
            .clone();
        let params = self.parse_params()?;

        let return_ty = if self.peek().kind() != &TokenKind::LBrace {
            self.parse_type()?
        } else {
            TolType::Void
        };

        let block = self.parse_block()?;
        let end = block.span_ref().end;

        Ok(Stmt::new(
            StmtKind::Paraan {
                ident,
                params,
                return_ty,
                block: Box::new(block),
            },
            start..end,
        ))
    }

    fn parse_block(&mut self) -> Result<Stmt, CompilerError> {
        let start = self
            .consume(TokenKind::LBrace, "`{`", None)?
            .span_ref()
            .start;

        let mut stmts = Vec::new();
        while self.peek().kind() != &TokenKind::RBrace {
            dbg!(self.peek().kind());
            stmts.push(self.parse_stmt()?);
        }

        let end = self.consume(TokenKind::RBrace, "`}`", None)?.span_ref().end;

        Ok(Stmt::new(StmtKind::Block { stmts }, start..end))
    }

    fn parse_params(&mut self) -> Result<Vec<Param>, CompilerError> {
        self.consume(TokenKind::LParen, "`(` pagkatapos ng pangalan", None)?;

        let mut params = Vec::new();
        while self.peek().kind() != &TokenKind::RParen {
            let ident = self
                .consume(TokenKind::Identifier, "pangalan", None)?
                .clone();
            let start = ident.span_ref().start;
            self.consume(
                TokenKind::Na,
                "`na` pagkatapos ng pangalan",
                Some("ang `na` ay nilalagay sa gitna ng pangalan at tipo"),
            )?;
            let ty = self.parse_type()?;
            let end = self.peek().span_ref().end;
            params.push(Param::new(ident, ty, start..end));

            consume_delimiter_or_optional_comma!(self, TokenKind::RParen, "`,` o `)`");
        }

        self.consume(TokenKind::RParen, "`)` pagkatapos ng pangalan", None)?;

        Ok(params)
    }

    fn parse_habang(&mut self) -> Result<Stmt, CompilerError> {
        let start = self
            .consume(TokenKind::Habang, "`habang`", None)?
            .span_ref()
            .start;

        let cond = self.parse_expression(0)?;
        let block = self.parse_block()?;
        let end = block.span_ref().end;

        Ok(Stmt::new(
            StmtKind::Habang {
                cond,
                block: Box::new(block),
            },
            start..end,
        ))
    }

    fn parse_kung(&mut self) -> Result<Stmt, CompilerError> {
        let start = self
            .consume(TokenKind::Kung, "`kung`", None)?
            .span_ref()
            .start;

        let mut branches = Vec::new();
        let cond = Some(self.parse_expression(0)?);
        let block = self.parse_block()?;
        let branch_end = block.span_ref().end;
        branches.push(KungBranch::new(cond, block, start..branch_end));

        let mut end = branch_end;
        while self.peek().kind() == &TokenKind::Kungdi {
            let branch_start = self.advance().span_ref().start; // Consume `kungdi` ang mark
            // as branch_start
            let cond = if self.peek().kind() != &TokenKind::LBrace {
                Some(self.parse_expression(0)?)
            } else {
                None
            };
            let block = self.parse_block()?;
            let branch_end = block.span_ref().end;
            end = branch_end;
            branches.push(KungBranch::new(cond, block, branch_start..branch_end));
        }

        Ok(Stmt::new(StmtKind::Kung { branches }, start..end))
    }

    fn parse_ibalik(&mut self) -> Result<Stmt, CompilerError> {
        let start = self
            .consume(TokenKind::Ibalik, "`ibalik`", None)?
            .span_ref()
            .start;

        let rhs = if self.peek().kind() != &TokenKind::Semicolon {
            Some(self.parse_expression(0)?)
        } else {
            None
        };

        let end = self
            .consume(
                TokenKind::Semicolon,
                "`;` pagkatapos ng ibalik na statement",
                None,
            )?
            .span_ref()
            .end;

        Ok(Stmt::new(StmtKind::Ibalik { rhs }, start..end))
    }

    fn parse_para(&mut self) -> Result<Stmt, CompilerError> {
        let start = self
            .consume(TokenKind::Para, "`para`", None)?
            .span_ref()
            .start;
        let bind = self
            .consume(TokenKind::Identifier, "pangalan pagkatapos ng `para`", None)?
            .clone();
        self.consume(TokenKind::Sa, "`sa` pagkatapos ng pangalan", None)?;
        let iter = self.parse_expression(0)?;
        let block = self.parse_block()?;
        let end = block.span_ref().end;

        Ok(Stmt::new(
            StmtKind::Para {
                bind,
                iter,
                block: Box::new(block),
            },
            start..end,
        ))
    }

    fn parse_expression(&mut self, prec: u8) -> Result<Expr, CompilerError> {
        let mut left = self.nud()?;

        while !self.is_at_end() {
            let op = self.peek().kind();
            if op.prec() <= prec {
                break;
            }

            let op = self.advance().clone();
            left = self.led(&op, left)?;
        }

        Ok(left)
    }

    fn nud(&mut self) -> Result<Expr, CompilerError> {
        let current_tok = self.peek();
        match current_tok.kind() {
            TokenKind::Integer => {
                let current_tok = self.advance();
                Ok(Expr::new(
                    ExprKind::Integer(current_tok.lexeme().to_string()),
                    current_tok.span(),
                ))
            }
            TokenKind::Float => {
                let current_tok = self.advance();
                Ok(Expr::new(
                    ExprKind::Float(current_tok.lexeme().to_string()),
                    current_tok.span(),
                ))
            }
            TokenKind::Tama | TokenKind::Mali => {
                let current_tok = self.advance();
                Ok(Expr::new(
                    ExprKind::Boolean(current_tok.lexeme().to_string()),
                    current_tok.span(),
                ))
            }
            TokenKind::Identifier => {
                let current_tok = self.advance();
                Ok(Expr::new(
                    ExprKind::Identifier(current_tok.lexeme().to_string()),
                    current_tok.span(),
                ))
            }
            TokenKind::CharLiteral => {
                let current_tok = self.advance();
                Ok(Expr::new(
                    ExprKind::Char(current_tok.lexeme().to_string()),
                    current_tok.span(),
                ))
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expression(0)?;
                self.consume(TokenKind::RParen, "`)`", None)?;

                Ok(expr)
            }
            TokenKind::Amper => {
                let op = self.advance().clone();
                let start = op.span_ref().start;

                let expr = self.parse_expression(0)?;
                let end = expr.span_ref().end;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op,
                        rhs: Box::new(expr),
                    },
                    start..end,
                ))
            }
            TokenKind::Star => {
                let op = self.advance().clone();
                let start = op.span_ref().start;

                let expr = self.parse_expression(0)?;
                let end = expr.span_ref().end;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op,
                        rhs: Box::new(expr),
                    },
                    start..end,
                ))
            }
            _ => Err(CompilerError::UnexpectedToken {
                expected: "expresyon".to_string(),
                found: current_tok.lexeme().to_string(),
                token_span: current_tok.span().into(),
                help: None,
            }),
        }
    }

    fn led(&mut self, op: &Token, left: Expr) -> Result<Expr, CompilerError> {
        let prec = match op.kind().assoc() {
            Some(Associativity::Left) => op.kind().prec(),
            Some(Associativity::Right) => op.kind().prec() + 1,
            _ => unreachable!(),
        };

        match op.kind() {
            TokenKind::PlusEqual
            | TokenKind::MinusEqual
            | TokenKind::StarEqual
            | TokenKind::SlashEqual
            | TokenKind::Equal
            | TokenKind::PipePipe
            | TokenKind::AmperAmper
            | TokenKind::EqualEqual
            | TokenKind::BangEqual
            | TokenKind::Less
            | TokenKind::Great
            | TokenKind::LessEqual
            | TokenKind::GreatEqual
            | TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash => {
                let right = self.parse_expression(prec)?;
                let span = left.span_ref().start..right.span_ref().end;

                Ok(Expr::new(
                    ExprKind::Binary {
                        left: Box::new(left),
                        op: op.clone(),
                        right: Box::new(right),
                    },
                    span,
                ))
            }
            TokenKind::LParen => self.parse_fncall(left),
            TokenKind::Amper => todo!(),
            TokenKind::Pipe => todo!(),
            _ => unreachable_bug!(),
        }
    }

    fn parse_fncall(&mut self, left: Expr) -> Result<Expr, CompilerError> {
        let mut args = Vec::new();
        let start = left.span_ref().start;

        while self.peek().kind() != &TokenKind::RParen {
            args.push(self.parse_expression(0)?);

            consume_delimiter_or_optional_comma!(self, TokenKind::RParen, "`,` o `)`");
        }

        let end = self.consume(TokenKind::RParen, "`)`", None)?.span_ref().end;

        Ok(Expr::new(
            ExprKind::FnCall {
                callee: Box::new(left),
                args,
            },
            start..end,
        ))
    }

    fn parse_type(&mut self) -> Result<TolType, CompilerError> {
        let current_kind = self.peek().kind();
        if let Some(t) = TolType::from_primitve(current_kind) {
            self.advance();
            return Ok(t);
        }

        match current_kind {
            TokenKind::Identifier => Ok(TolType::UnknownIdentifier(
                self.advance().lexeme().to_string(),
            )),
            // TokenKind::LBracket => {
            //     self.advance();
            //
            //     let size_tok = match self.peek().kind() {
            //         TokenKind::Integer => Some(self.advance()),
            //         TokenKind::RBracket => None,
            //         _ => {
            //             return Err(CompilerError::UnexpectedToken {
            //                 expected: "integer".to_string(),
            //                 found: self.peek().lexeme().to_string(),
            //                 token_span: self.peek().span().into(),
            //                 help: Some("Mga integer lamang ang pwede sa loob ng `[ ]`".to_string()),
            //             });
            //         }
            //     }
            //     .cloned();
            //
            //     self.consume(TokenKind::RBracket, "`]`", None)?;
            //
            //     let inner = self.parse_type()?;
            //     Ok(match size_tok {
            //         Some(sz) => TolType::Array {
            //             inner: Box::new(inner),
            //             len: match sz.lexeme().parse::<usize>() {
            //                 Ok(t) => t,
            //                 Err(e) => {
            //                     return Err(CompilerError::from_parse_int_with_span(e, sz.span()));
            //                 }
            //             },
            //         },
            //         None => TolType::Slice {
            //             inner: Box::new(inner),
            //         },
            //     })
            // }
            TokenKind::Star => {
                self.advance();

                let pointee = self.parse_type()?;
                Ok(TolType::Pointer(Box::new(pointee)))
            }
            _ => {
                let found = self.peek();
                let (found, token_span) = { (found.lexeme().to_string(), found.span().into()) };
                self.advance();
                Err(CompilerError::UnexpectedToken {
                    expected: "tipo".to_string(),
                    found,
                    token_span,
                    help: None,
                })
            }
        }
    }

    fn synchronize(&mut self) {
        self.advance();

        while !self.is_at_end() {
            let previous = &self.ctx.tokens()[self.current - 1];

            // Tokens provided here are statement delimiters
            if matches!(previous.kind(), TokenKind::Semicolon | TokenKind::RBrace) {
                return;
            }

            if self.peek().kind().starts_a_statement() {
                return;
            }

            self.advance();
        }
    }

    fn peek(&self) -> &Token {
        if self.is_out_of_bounds() {
            panic!("Trying to peek while out of bounds")
        }

        &self.ctx.tokens()[self.current]
    }

    fn advance(&mut self) -> &Token {
        if self.is_out_of_bounds() {
            panic!("Trying to advance while out of bounds")
        }

        self.current += 1;
        &self.ctx.tokens()[self.current - 1]
    }

    fn consume(
        &mut self,
        expected: TokenKind,
        expected_str: &str,
        help: Option<&str>,
    ) -> Result<&Token, CompilerError> {
        if self.is_out_of_bounds() {
            panic!("Trying to consume while out of bounds")
        }

        if self.peek().kind() == &expected {
            Ok(self.advance())
        } else {
            Err(CompilerError::UnexpectedToken {
                expected: expected_str.to_string(),
                found: self.peek().lexeme().to_string(),
                token_span: self.peek().span().into(),
                help: help.map(|s| s.to_string()),
            })
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.ctx.tokens().len() - 1 // This points to the EOF token
    }

    fn is_out_of_bounds(&self) -> bool {
        self.current >= self.ctx.tokens().len()
    }
}
