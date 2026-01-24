use std::ops::Range;

use crate::compiler::error::CompilerError;
use logos::{Lexer, Logos};

pub type Span = Range<usize>;

pub struct Token {
    lexeme: String,
    kind: TokenKind,
    span: Span,
}

impl Token {
    pub fn new(lexeme: String, kind: TokenKind, span: Span) -> Self {
        Self { lexeme, kind, span }
    }
}

#[derive(Logos, Clone, Debug)]
#[logos(skip r"[ \t\n\r]+")]
#[logos(error = CompilerError)]
pub enum TokenKind {
    // Keywords
    #[token("ang")]
    Ang,
    #[token("dapat")]
    Dapat,
    #[token("paraan")]
    Paraan,
    #[token("habang")]
    Habang,
    #[token("kung")]
    Kung,
    #[token("kungdi")]
    Kungdi,
    #[token("hinto")]
    Hinto,
    #[token("tama")]
    Tama,
    #[token("mali")]
    Mali,
    #[token("para")]
    Para,
    #[token("sa")]
    Sa,
    #[token("na")]
    Na,
    #[token("hindi")]
    Hindi,
    #[token("ibalik")]
    Ibalik,

    // Delimiters
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token(";")]
    Semicolon,

    // Operators
    #[token("+")]
    Plus,
    #[token("+=")]
    PlusEqual,
    #[token("-")]
    Minus,
    #[token("-=")]
    MinusEqual,
    #[token("*")]
    Star,
    #[token("*=")]
    StarEqual,
    #[token("/")]
    Slash,
    #[token("/=")]
    SlashEqual,
    #[token("=")]
    Equal,
    #[token("==")]
    EqualEqual,
    #[token("!=")]
    BangEqual,
    #[token("<")]
    Less,
    #[token(">")]
    Great,
    #[token("<=")]
    LessEqual,
    #[token(">=")]
    GreatEqual,
    #[token("&&")]
    AmperAmper,
    #[token("||")]
    PipePipe,

    // Literals
    #[regex(r"[0-9]([0-9_]*[0-9])?")]
    Integer,
    #[regex(r"[0-9]([0-9_]*[0-9])?\.[0-9]([0-9_]*[0-9])?")]
    Float,
    #[token(r#"""#, TokenKind::lex_string)]
    String(String /* value */),
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Identifier,
    #[regex(r"--[^\n]*", logos::skip, allow_greedy = true)]
    Comment,

    // Others
    #[token(":")]
    Colon,
    #[token(",")]
    Comma,

    // Primitives
    #[token("num8")]
    Num8,
    #[token("num16")]
    Num16,
    #[token("num32")]
    Num32,
    #[token("num64")]
    Num64,
    #[token("sukat")]
    Sukat,
    #[token("unum8")]
    Unum8,
    #[token("unum16")]
    Unum16,
    #[token("unum32")]
    Unum32,
    #[token("unum64")]
    Unum64,
    #[token("usukat")]
    Usukat,
    #[token("f32")]
    F32,
    #[token("f64")]
    F64,
    #[token("bool")]
    Bool,
    #[token("karakter")]
    Karakter,

    // Special
    Eof,
}

impl TokenKind {
    /// Returns true if this token kind can start a standalone expression.
    /// Think of standalone expressions as like statements in C
    pub fn starts_a_standalone_expression(&self) -> bool {
        matches!(
            self,
            TokenKind::Ang
                | TokenKind::Dapat
                | TokenKind::Paraan
                | TokenKind::Habang
                | TokenKind::Kung
                | TokenKind::Para
                | TokenKind::Ibalik
        )
    }

    /// Handles lexing string literals. Returns an appropriate error when it fails to lex said
    /// string.
    pub fn lex_string(lexer: &mut Lexer<TokenKind>) -> Result<String, CompilerError> {
        let string_start = lexer.span();
        let mut lexer2 = lexer.clone().morph::<StringContext>();
        let mut string = String::new();
        while let Some(tok) = lexer2.next() {
            dbg!(lexer2.slice());
            match tok {
                Ok(StringContext::Quote) => {
                    *lexer = lexer2.clone().morph();
                    return Ok(string);
                }
                Ok(StringContext::Backslash) => {
                    lexer.next();
                    let escaped = match lexer2.slice() {
                        "n" => '\n',
                        "\\" => '\\',
                        "t" => '\t',
                        "\"" => '"',
                        _ => {
                            *lexer = lexer2.clone().morph();
                            return Err(CompilerError::InvalidEscapeCharacter {
                                escaped_char: lexer2.span().into(),
                            });
                        }
                    };
                    *lexer = lexer2.clone().morph();

                    string.push(escaped);
                }
                Ok(StringContext::Newline) => {
                    *lexer = lexer2.clone().morph();
                    return Err(CompilerError::UnterminatedStringWithNewline {
                        string_start: string_start.into(),
                        newline_span: lexer2.span().into(),
                    });
                }
                Ok(StringContext::Content) => string.push_str(lexer2.slice()),
                Err(()) => panic!("Invalid character encountered, this is a bug."),
            }
        }

        *lexer = lexer2.clone().morph();

        // Reaching this point means it never returned at StringContext::Quote = not closed
        Err(CompilerError::UnterminatedString {
            string_start: string_start.into(),
        })
    }
}
// impl fmt::Display for Primitive {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         match self {
//             Primitive::Num8 => write!(f, "num8"),
//             Primitive::Num16 => write!(f, "num16"),
//             Primitive::Num32 => write!(f, "num32"),
//             Primitive::Num64 => write!(f, "num64"),
//             Primitive::Sukat => write!(f, "sukat"),
//             Primitive::Unum8 => write!(f, "unum8"),
//             Primitive::Unum16 => write!(f, "unum16"),
//             Primitive::Unum32 => write!(f, "unum32"),
//             Primitive::Unum64 => write!(f, "unum64"),
//             Primitive::Usukat => write!(f, "usukat"),
//             Primitive::F32 => write!(f, "f32"),
//             Primitive::F64 => write!(f, "f64"),
//             Primitive::Bool => write!(f, "bool"),
//             Primitive::Karakter => write!(f, "karakter"),
//         }
//     }
// }

/// Contexts for callbacks
#[derive(Logos, Clone, Debug)]
enum StringContext {
    #[token("\"")]
    Quote,

    #[token("\\")]
    Backslash,

    #[token("\n")]
    Newline,

    #[regex(r#"[^"\n\\]+"#)]
    Content,
}
