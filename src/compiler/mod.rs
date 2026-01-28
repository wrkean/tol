use std::fs;

use crate::{
    compiler::{
        compiler_config::Config,
        error::{CompilerError, ErrorReporter},
    },
    lexer::Lexer,
    parser::Parser,
    semantic_analysis::Analyzer,
};

pub mod compiler_config;
pub mod error;

pub struct Compiler {
    config: Config,
    error_reporter: ErrorReporter,
    root_source: Option<String>,
}

impl Compiler {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            error_reporter: ErrorReporter::new(),
            root_source: None,
        }
    }

    pub fn compile(&mut self) {
        if let Err(e) = self.load_source_code() {
            // Early report for now
            eprintln!("{:?}", miette::Report::new(e));
            return;
        }

        let source_code = self.root_source.as_ref().unwrap();
        let owned_source = source_code.to_owned();
        let mut lexer = Lexer::new(source_code, Some(&mut self.error_reporter));
        let tokens = lexer.lex();
        for tok in tokens.iter() {
            println!("{:?} => {}", tok.kind(), tok.lexeme());
        }
        let mut parser = Parser::new(tokens, &mut self.error_reporter);
        let ast = parser.parse();
        for stmt in ast.iter() {
            println!("{:#?}", stmt);
        }

        let mut analyzer = Analyzer::new();
        analyzer.analyze(ast, &mut self.error_reporter);

        self.error_reporter
            .with_source_code(owned_source)
            .clone()
            .report();
    }

    fn load_source_code(&mut self) -> Result<(), CompilerError> {
        let source_code = fs::read_to_string(&self.config.input)?;
        self.root_source = Some(source_code);

        Ok(())
    }
}
