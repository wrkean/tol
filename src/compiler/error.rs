#![allow(unused)]

use std::{io, sync::Arc};

use colored::Colorize;
use miette::{Diagnostic, SourceSpan};
use thiserror::Error;

/// Main compiler error
#[derive(Error, Debug, Diagnostic, Clone, Default, PartialEq)]
pub enum CompilerError {
    #[error("{}: {}", "Mali sa lexer".bright_red(), message)]
    Lexer {
        message: String,

        #[label("ito")]
        span: SourceSpan,

        #[help]
        help: Option<String>,
    },

    #[error("{}", "hindi naitapos na string".bright_red())]
    #[diagnostic(help("subukang lagyan ng isa pang `\"` bago matapos ang file"))]
    UnterminatedString {
        #[label("walang kapares na `\"`")]
        string_start: SourceSpan,
    },

    #[error("{}", "hindi naitapos na karakter".bright_red())]
    #[diagnostic(help(
        "ang mga character ay karaniwang isang karakter lamang, o mahigit sa isa kung nagsisimula ito sa `\\`"
    ))]
    UnterminatedChar {
        #[label("walang kapares na `'`")]
        char_start: SourceSpan,
    },

    #[error("{}", "hindi naitapos na string".bright_red())]
    // TODO: Suggest a string that supports multiline instead
    #[diagnostic(help("tanggalin ang newline at palitan ito ng `\"`"))]
    UnterminatedStringWithNewline {
        #[label("walang kapares na `\"`")]
        string_start: SourceSpan,

        #[label("dahil may nakita nang newline dito kahit hindi pa naisarado ang string")]
        newline_span: SourceSpan,
    },

    #[error("{}", "maling ineskapong karakter".bright_red())]
    InvalidEscapeCharacter {
        #[label("mali ito")]
        escaped_char: SourceSpan,
    },

    #[error("{}", "hindi pwedeng suffix sa literal".bright_red())]
    #[help("Halimbawa ng suffix: (u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64)")]
    InvalidSuffix {
        #[label("Ito")]
        span: SourceSpan,
    },

    #[error("{}", "hindi inaasahang token".bright_red())]
    UnexpectedToken {
        expected: String,
        found: String,

        #[label("umasa ng {} pero nakita ay `{}", expected, found)]
        token_span: SourceSpan,

        #[help]
        help: Option<String>,
    },

    #[error("{}", "maling pagsimula ng isang statement".bright_red())]
    InvalidStartOfStatement {
        #[label("hindi ito maaaring magsimula ng statement")]
        found_span: SourceSpan,
    },

    #[error("{}", "naideklara ulit ang simbolo sa kasalukuyang sakop".bright_red())]
    #[diagnostic(help(
        "maaari lamang maideklara ang parehong simbolo kung hindi sila nasa kaparehong sakop"
    ))]
    Redeclaration {
        #[label("naideklara na dito")]
        declared_span: SourceSpan,

        #[label("ngunit naideklara ulit dito sa kaparehong sakop")]
        redeclared_span: SourceSpan,
    },

    #[error("{}: {}", "mali sa I/O".bright_red(), message.bright_cyan())]
    IO { message: String },

    #[error("{}: {}", "may nakitang error".bright_red(), message.bright_cyan())]
    Other { message: String },

    #[default]
    #[error("{}. {}", "Default error".bright_red(), "Ito ay isang bug.".bright_cyan())]
    Default,
}

impl From<io::Error> for CompilerError {
    fn from(value: io::Error) -> Self {
        Self::IO {
            message: value.to_string(),
        }
    }
}

/// Handles collection and reporting of errors.
#[derive(Clone)]
pub struct ErrorReporter {
    errors: Vec<CompilerError>,
    source_code: Option<String>,
}

impl ErrorReporter {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            source_code: None,
        }
    }

    /// Add an error into the collection.
    pub fn add_error(&mut self, error: CompilerError) -> &mut Self {
        self.errors.push(error);

        self
    }

    /// Affects how the report looks. With source code, errors are displayed with the
    /// given source code. Used for errors that needs a span on the source code.
    pub fn with_source_code(&mut self, source_code: String) -> &mut Self {
        self.source_code = Some(source_code);

        self
    }

    /// Report each error
    pub fn report(self) {
        match self.source_code {
            Some(s) => {
                let src = Arc::<str>::from(s);

                for e in self.errors {
                    eprintln!(
                        "{:?}",
                        miette::Report::new(e).with_source_code(Arc::clone(&src))
                    );
                }
            }
            None => {
                for e in self.errors {
                    eprintln!("{:?}", miette::Report::new(e));
                }
            }
        }
    }

    pub fn errors_mut(&mut self) -> &mut Vec<CompilerError> {
        &mut self.errors
    }
}
