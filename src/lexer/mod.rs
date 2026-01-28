use std::{iter::Peekable, str::Chars};

use crate::{
    compiler::error::{CompilerError, ErrorReporter},
    lexer::token::{Span, Token, TokenKind},
    toltype::TolType,
};

pub mod token;

struct LexingCtx {
    pub last_token: Option<Token>,
}

pub struct Lexer<'src, 'errep> {
    source_code: &'src str,
    source_iter: Peekable<Chars<'src>>,
    start: usize,
    current: usize,
    error_reporter: Option<&'errep mut ErrorReporter>,
    lex_ctx: LexingCtx,
}

impl<'src, 'errep> Lexer<'src, 'errep> {
    pub fn new(source_code: &'src str, error_reporter: Option<&'errep mut ErrorReporter>) -> Self {
        let source_iter = source_code.chars().peekable();

        Self {
            source_code,
            source_iter,
            start: 0,
            current: 0,
            error_reporter,
            lex_ctx: LexingCtx { last_token: None },
        }
    }

    /// Runs the lexer. Turns the source code into a list of tokens.
    pub fn lex(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while self.peek().is_some() {
            self.start = self.current;

            match self.lex_token() {
                Ok(Some(t)) => {
                    self.lex_ctx.last_token = Some(t.clone());
                    tokens.push(t)
                }
                Err(e) => match self.error_reporter.as_mut() {
                    Some(errep) => {
                        errep.add_error(e);
                    }
                    None => {}
                },
                _ => {} // Ignore Nones
            }
        }
        // Add EOF at the very end of the token stream
        tokens.push(self.new_token(TokenKind::Eof, Some("<EOF>")));

        tokens
    }

    fn lex_token(&mut self) -> Result<Option<Token>, CompilerError> {
        let Some(ch) = self.advance() else {
            unreachable!()
        };
        let tok = match ch {
            '(' => self.new_token(TokenKind::LParen, None),
            ')' => self.new_token(TokenKind::RParen, None),
            '{' => self.new_token(TokenKind::LBrace, None),
            '}' => self.new_token(TokenKind::RBrace, None),
            '[' => self.new_token(TokenKind::LBracket, None),
            ']' => self.new_token(TokenKind::RBracket, None),
            ',' => self.new_token(TokenKind::Comma, None),
            ':' => self.new_token(TokenKind::Colon, None),
            ';' => self.new_token(TokenKind::Semicolon, None),
            '"' => self.lex_string()?,
            '\'' => self.lex_char()?,
            '+' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::PlusEqual, None)
                } else {
                    self.new_token(TokenKind::Plus, None)
                }
            }
            '*' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::StarEqual, None)
                } else {
                    self.new_token(TokenKind::Star, None)
                }
            }
            '/' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::SlashEqual, None)
                } else {
                    self.new_token(TokenKind::Slash, None)
                }
            }
            '-' => {
                // Comments
                if self.match_char('-') {
                    while let Some(c) = self.advance() {
                        if c == '\n' {
                            break;
                        }
                    }

                    return Ok(None);
                } else if self.match_char('>') {
                    self.new_token(TokenKind::ThinArrow, None)
                } else if self.match_char('=') {
                    self.new_token(TokenKind::MinusEqual, None)
                } else {
                    self.new_token(TokenKind::Minus, None)
                }
            }
            '=' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::EqualEqual, None)
                } else if self.match_char('>') {
                    self.new_token(TokenKind::FatArrow, None)
                } else {
                    self.new_token(TokenKind::Equal, None)
                }
            }
            '|' => {
                if self.match_char('|') {
                    self.new_token(TokenKind::PipePipe, None)
                } else {
                    self.new_token(TokenKind::Pipe, None)
                }
            }
            '&' => {
                if self.match_char('&') {
                    self.new_token(TokenKind::AmperAmper, None)
                } else {
                    self.new_token(TokenKind::Amper, None)
                }
            }
            '!' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::BangEqual, None)
                } else {
                    self.new_token(TokenKind::Bang, None)
                }
            }
            '<' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::LessEqual, None)
                } else {
                    self.new_token(TokenKind::Less, None)
                }
            }
            '>' => {
                if self.match_char('=') {
                    self.new_token(TokenKind::GreatEqual, None)
                } else {
                    self.new_token(TokenKind::Great, None)
                }
            }
            '\r' | '\t' | ' ' => return Ok(None),
            '\n' => {
                return Ok(self.infer_semicolon());
            }
            _ => {
                if ch.is_alphabetic() || ch == '_' {
                    self.lex_keyword_or_ident()
                } else if ch.is_numeric() {
                    if ch == '0' {
                        let lexing_mode = match self.peek() {
                            Some('b') => NumberLexingMode::Binary,
                            Some('x') => NumberLexingMode::Hexal,
                            Some('o') => NumberLexingMode::Octal,
                            _ => NumberLexingMode::Normal,
                        };

                        self.lex_number(lexing_mode)?
                    } else {
                        self.lex_number(NumberLexingMode::Normal)?
                    }
                } else {
                    return Err(CompilerError::Lexer {
                        message: "hindi ito parte ng sintaks".to_string(),
                        span: self.span().into(),
                        help: Some("subukan itong tanggalin".to_string()),
                    });
                }
            }
        };

        Ok(Some(tok))
    }

    fn lex_string(&mut self) -> Result<Token, CompilerError> {
        let string_start = self.span();
        let mut strn = String::new();
        while let Some(ch) = self.advance() {
            match ch {
                '\n' => {
                    return Err(CompilerError::UnterminatedStringWithNewline {
                        string_start: string_start.into(),
                        newline_span: (self.current - 1..self.current).into(),
                    });
                }
                '"' => {
                    break;
                }
                '\\' => {
                    let escape_start = self.current - 1;
                    strn.push(match self.advance() {
                        Some('n') => '\n',
                        Some('r') => '\r',
                        Some('\'') => '\'',
                        Some('\"') => '\"',
                        Some('\\') => '\\',
                        Some('t') => '\t',
                        Some('0') => '\0',
                        None => {
                            return Err(CompilerError::UnterminatedString {
                                string_start: string_start.into(),
                            });
                        }
                        _ => {
                            let escape_end = self.current;
                            return Err(CompilerError::InvalidEscapeCharacter {
                                escaped_char: (escape_start..escape_end).into(),
                            });
                        }
                    })
                }
                _ => strn.push(ch),
            }
        }

        Ok(self.new_token(TokenKind::String, Some(&strn)))
    }

    fn lex_char(&mut self) -> Result<Token, CompilerError> {
        let char_start = self.span();
        let ch = match self.advance() {
            Some('\\') => {
                let escape_start = self.current - 1;
                match self.advance() {
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('\'') => '\'',
                    Some('\"') => '\"',
                    Some('\\') => '\\',
                    Some('t') => '\t',
                    Some('0') => '\0',
                    None => {
                        return Err(CompilerError::UnterminatedChar {
                            char_start: char_start.into(),
                        });
                    }
                    _ => {
                        let escape_end = self.current;
                        return Err(CompilerError::InvalidEscapeCharacter {
                            escaped_char: (escape_start..escape_end).into(),
                        });
                    }
                }
            }
            Some(c) => c,
            None => {
                return Err(CompilerError::UnterminatedChar {
                    char_start: char_start.into(),
                });
            }
        };

        if !self.match_char('\'') {
            Err(CompilerError::UnterminatedChar {
                char_start: char_start.into(),
            })
        } else {
            Ok(self.new_token(TokenKind::CharLiteral, Some(&ch.to_string())))
        }
    }

    fn lex_number(&mut self, lexing_mode: NumberLexingMode) -> Result<Token, CompilerError> {
        let tok = match lexing_mode {
            NumberLexingMode::Normal => self.lex_normal_number()?,
            NumberLexingMode::Binary => self.lex_binary(),
            NumberLexingMode::Hexal => self.lex_hex(),
            NumberLexingMode::Octal => self.lex_oct(),
        };

        Ok(tok)
    }

    fn lex_normal_number(&mut self) -> Result<Token, CompilerError> {
        let mut is_float = false;
        while let Some(ch) = self.peek() {
            if !ch.is_numeric() && !matches!(ch, '.' | '_') {
                break;
            }

            if ch == '.' {
                is_float = true;
            }

            self.advance();
        }

        // Lex suffix
        let mut suffix = String::new();
        let suffix_start = self.current;
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() {
                suffix.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        if !suffix.is_empty() {
            TolType::from_suffix(&suffix, suffix_start)?;
        }

        let lexed = &self.source_code[self.start..self.current];
        let number_without_underscores: String = lexed.chars().filter(|&c| c != '_').collect();
        Ok(if is_float {
            self.new_token(TokenKind::Float, Some(&number_without_underscores))
        } else {
            self.new_token(TokenKind::Integer, Some(&number_without_underscores))
        })
    }

    fn lex_binary(&mut self) -> Token {
        self.advance(); // Consumes 'b'

        while let Some(ch) = self.peek() {
            if !matches!(ch, '0' | '1' | '_') {
                break;
            }

            self.advance();
        }

        let without_underscores: String = self.source_code[self.start..self.current]
            .chars()
            .filter(|&c| c != '_')
            .collect();
        self.new_token(TokenKind::Binary, Some(&without_underscores))
    }

    fn lex_hex(&mut self) -> Token {
        self.advance(); // Consumes 'x'

        while let Some(ch) = self.peek() {
            if !matches!(
                ch.to_ascii_lowercase(),
                '0' | '1'
                    | '2'
                    | '3'
                    | '4'
                    | '5'
                    | '6'
                    | '7'
                    | '8'
                    | '9'
                    | 'a'
                    | 'b'
                    | 'c'
                    | 'd'
                    | 'e'
                    | 'f'
                    | '_'
            ) {
                break;
            }

            self.advance();
        }

        let without_underscores: String = self.source_code[self.start..self.current]
            .chars()
            .filter(|&c| c != '_')
            .collect();
        self.new_token(TokenKind::Hexa, Some(&without_underscores))
    }

    fn lex_oct(&mut self) -> Token {
        self.advance(); // Consumes 'o'

        while let Some(ch) = self.peek() {
            if !matches!(
                ch.to_ascii_lowercase(),
                '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '_'
            ) {
                break;
            }

            self.advance();
        }

        let without_underscores: String = self.source_code[self.start..self.current]
            .chars()
            .filter(|&c| c != '_')
            .collect();
        self.new_token(TokenKind::Octa, Some(&without_underscores))
    }

    fn lex_keyword_or_ident(&mut self) -> Token {
        while let Some(ch) = self.peek() {
            if !ch.is_alphanumeric() && ch != '_' {
                break;
            }
            self.advance();
        }

        let lexed = &self.source_code[self.start..self.current];
        match TokenKind::from_keyword(lexed) {
            Some(k) => self.new_token(k, Some(lexed)),
            None => self.new_token(TokenKind::Identifier, Some(lexed)),
        }
    }

    fn infer_semicolon(&mut self) -> Option<Token> {
        let last_tok = self.lex_ctx.last_token.as_ref();
        match last_tok {
            Some(t) => {
                if t.kind().is_semicolon_inferrable() {
                    Some(self.new_token(TokenKind::Semicolon, Some(";")))
                } else {
                    None
                }
            }
            None => None,
        }
    }

    fn new_token(&self, kind: TokenKind, lexeme: Option<&str>) -> Token {
        match lexeme {
            Some(s) => Token::new(s.to_string(), kind, self.span()),
            None => Token::new(self.source_code[self.span()].to_string(), kind, self.span()),
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.source_iter.peek().copied()
    }

    fn span(&self) -> Span {
        self.start..self.current
    }

    fn advance(&mut self) -> Option<char> {
        self.current += 1;
        self.source_iter.next()
    }

    fn match_char(&mut self, matching: char) -> bool {
        if let Some(ch) = self.peek() {
            if ch == matching {
                self.advance();
                true
            } else {
                false
            }
        } else {
            false
        }
    }
}

enum NumberLexingMode {
    Normal,
    Binary,
    Hexal,
    Octal,
}

#[cfg(test)]
mod test {
    use super::*;
    use TokenKind::*;

    #[test]
    fn single_char() {
        let mut lexer = Lexer::new("()[]{};:,=!+-*/<>", None);
        let tokens = lexer
            .lex()
            .into_iter()
            .map(|t| t.kind().to_owned())
            .collect::<Vec<_>>();

        assert_eq!(
            &tokens,
            &[
                LParen, RParen, LBracket, RBracket, LBrace, RBrace, Semicolon, Colon, Comma, Equal,
                Bang, Plus, Minus, Star, Slash, Less, Great, Eof,
            ]
        );
    }

    #[test]
    fn compound_char() {
        // Intentionally not spaced to know if they are lexed correctly
        let mut lexer = Lexer::new("->=>+=-=*=/===||&&!=<=>=", None);
        let tokens = lexer
            .lex()
            .into_iter()
            .map(|t| t.kind().to_owned())
            .collect::<Vec<_>>();

        assert_eq!(
            &tokens,
            &[
                ThinArrow, FatArrow, PlusEqual, MinusEqual, StarEqual, SlashEqual, EqualEqual,
                PipePipe, AmperAmper, BangEqual, LessEqual, GreatEqual, Eof
            ]
        );
    }

    #[test]
    fn string_literals() {
        let mut lexer = Lexer::new(r#""hello" "with\nescape" "unterminated"#, None);
        let tokens = lexer.lex();
        assert_eq!(tokens[0].kind(), &String);
        assert_eq!(tokens[0].lexeme(), "hello");

        assert_eq!(tokens[1].kind(), &String);
        assert_eq!(tokens[1].lexeme(), "with\nescape");
    }

    #[test]
    fn char_literals() {
        let mut lexer = Lexer::new(r#"'a' '\n' '\\' '#"#, None);
        let tokens = lexer.lex();
        assert_eq!(tokens[0].kind(), &CharLiteral);
        assert_eq!(tokens[0].lexeme(), "a");

        assert_eq!(tokens[1].kind(), &CharLiteral);
        assert_eq!(tokens[1].lexeme(), "\n");

        assert_eq!(tokens[2].kind(), &CharLiteral);
        assert_eq!(tokens[2].lexeme(), "\\");
    }

    #[test]
    fn numbers() {
        let mut lexer = Lexer::new("123 12.34 0b1010 0xFF 0o77", None);
        let tokens = lexer
            .lex()
            .into_iter()
            .map(|t| t.kind().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(&tokens, &[Integer, Float, Binary, Hexa, Octa, Eof]);
    }

    #[test]
    fn keywords() {
        let mut lexer = Lexer::new("ang dapat kung kungdi tama mali", None);
        let tokens = lexer
            .lex()
            .into_iter()
            .map(|t| t.kind().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(&tokens, &[Ang, Dapat, Kung, Kungdi, Tama, Mali, Eof])
    }
}
