#![allow(unused)]

use miette::{Diagnostic, SourceSpan};
use thiserror::Error;

#[derive(Error, Debug, Diagnostic, Clone, Default, PartialEq)]
pub enum CompilerError {
    #[error("hindi naitapos na string")]
    #[diagnostic(help("subukang lagyan ng isa pang `\"` bago matapos ang file"))]
    UnterminatedString {
        #[label("walang kapares na `\"`")]
        string_start: SourceSpan,
    },

    #[error("hindi naitapos na string")]
    // TODO: Suggest a string that supports multiline instead
    #[diagnostic(help("tanggalin ang newline at palitan ito ng `\"`"))]
    UnterminatedStringWithNewline {
        #[label("walang kapares na `\"`")]
        string_start: SourceSpan,

        #[label("dahil may nakita nang newline dito kahit hindi pa naisarado ang string")]
        newline_span: SourceSpan,
    },

    #[error("maling ineskapong karakter")]
    InvalidEscapeCharacter {
        #[label("mali ito")]
        escaped_char: SourceSpan,
    },

    #[default]
    #[error("May nakitang error")]
    Other,
}
