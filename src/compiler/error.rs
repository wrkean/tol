#![allow(unused)]

use std::{
    cmp::{self, Ordering},
    io, num,
    sync::Arc,
};

use colored::Colorize;
use miette::{Diagnostic, LabeledSpan, SourceSpan};
use thiserror::Error;

use crate::lexer::token::Span;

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

    #[error("{}", format!("hindi pwede sa labas ng function ang `{stmt_name}`").bright_red())]
    NonGlobalStmtInGlobal {
        stmt_name: String,

        #[label("tanggalin ito o ilagay sa loob ng isang paraan")]
        stmt_span: SourceSpan,
    },

    #[error("{}", "hindi naideklarang pangalan".bright_red())]
    UndeclaredSymbol {
        #[label("hindi pa ito naideklara")]
        symbol_span: SourceSpan,
    },

    #[error("{}", "hindi inaasahang tipo".bright_red())]
    UnexpectedType {
        expected: String,
        found: String,

        #[label("umasa ng `{expected}`, pero ang expresyong ito ay may tipong `{found}`")]
        expr_span: SourceSpan,
    },

    #[error("{}", format!("hindi macoerce ang dalawang tipo: `{ty1}` at `{ty2}`").bright_red())]
    TypeMismatch {
        ty1: String,
        ty2: String,

        #[label("ito ay `{ty1}`")]
        ty1_span: SourceSpan,

        #[label("ito ay `{ty2}`")]
        ty2_span: SourceSpan,
    },

    #[error("{}", format!("hindi macoece ang dalawang tipo: `{ty1}` at `{ty2}`").bright_red())]
    TypeMismatchInExpr {
        ty1: String,
        ty2: String,

        #[label("hindi magawa ang expresyong ito dahil hindi macoerce ang `{ty1}` at `{ty2}`")]
        expr_span: SourceSpan,
    },

    #[error("{}", "hindi magkapareho ang tipo ng mga elemento sa array".bright_red())]
    #[diagnostic(help(
        "subukang gawing kapareho ng tipo ng unang elemento na `{first_elem_ty}` ang iba pang mga elemento"
    ))]
    ArrayLitTypeMismatch {
        first_elem_ty: String,

        #[label("Sa loob ng array na ito")]
        array_lit_span: SourceSpan,
    },

    #[error("{}", "may mga error na naganap".bright_red())]
    RelatedErrors {
        #[related]
        errors: Vec<CompilerError>,
    },

    #[error("{}", "maling lvalue".bright_red())]
    #[diagnostic(help(
        "ang mga lvalue ay mga value na nilalagay sa kaliwa ng `=`. Halimbawa nito ay ang mga pangalan"
    ))]
    UnexpectedLvalue {
        #[label("ang expresyong ito ay hindi isang lvalue")]
        expr_span: SourceSpan,
    },

    #[error("{}", "maling value ang tinawag".bright_red())]
    NonCallableValue {
        #[label("ang expresyong ito ay hindi natatawag")]
        callee_span: SourceSpan,
    },

    #[error("{}", "tinawag ang hindi paraan".bright_red())]
    CallingNonFunction {
        #[label("hindi ito idineklara bilang paraan")]
        callee_span: SourceSpan,

        #[label("idineklara dito")]
        declared_span: SourceSpan,
    },

    #[error("{}", {
        match param_len.cmp(arg_len) {
            Ordering::Less => format!("nasobrahan ang nailagay na argumento ({}), umaasa lamang ng ({})", arg_len, param_len).bright_red(),
            Ordering::Greater => format!("kulang ang binigay na argumento ({}), umaasa ng ({})", arg_len, param_len).bright_red(),
            _ => unreachable!()
        }
    })]
    ParamsArgsCountMismatch {
        param_len: usize,
        arg_len: usize,

        #[label("{param_len} inaasahang argumento")]
        params_span: SourceSpan,

        #[label("ngunit {arg_len} ang naibigay na argumento")]
        args_span: SourceSpan,
    },

    #[error("{}", "walang kondisyon sa hindi pinakahuling `kungdi`".bright_red())]
    #[diagnostic(help(
        "maaari lamang na walang kondisyon ang `kungdi` kung ito ay pinakahuling `kungdi`"
    ))]
    NoCondOnNonLastKungBranch {
        #[label("kailangan na may kondisyon ang `kungdi` na ito")]
        kungdi_span: SourceSpan,
    },

    #[error("{}", error_msg.bright_red())]
    Custom {
        error_msg: String,

        #[label(collection)]
        labels: Vec<LabeledSpan>,

        #[help]
        help: Option<String>,
    },

    #[error("{}: {}", "mali sa I/O".bright_red(), message.bright_cyan())]
    IO { message: String },

    #[error("{}: {}", "nabigo sa pagparse ng integer".bright_red(), message.bright_cyan())]
    ParseInt {
        message: String,

        #[label("nabigong iparse ang integer na ito")]
        int_span: SourceSpan,
    },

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

impl CompilerError {
    pub fn from_parse_int_with_span(err: num::ParseIntError, int_span: Span) -> Self {
        let message = match err.kind() {
            num::IntErrorKind::InvalidDigit => "hindi numero ang naibigay",
            num::IntErrorKind::PosOverflow => "may overflow na naganap",
            num::IntErrorKind::NegOverflow => "may underflow na naganap",
            num::IntErrorKind::Empty => unreachable!(),
            _ => unreachable!(),
        };

        Self::ParseInt {
            message: message.to_string(),
            int_span: int_span.into(),
        }
    }
}

/// Handles collection and reporting of errors.
#[derive(Default, Clone)]
pub struct ErrorReporter {
    errors: Vec<CompilerError>,
}

impl ErrorReporter {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    /// Add an error into the collection.
    pub fn add_error(&mut self, error: CompilerError) -> &mut Self {
        self.errors.push(error);

        self
    }

    pub fn errors_mut(&mut self) -> &mut Vec<CompilerError> {
        &mut self.errors
    }

    pub fn errors(&self) -> &[CompilerError] {
        &self.errors
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}
