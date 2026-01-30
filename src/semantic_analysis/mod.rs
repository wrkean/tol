use std::collections::{HashMap, hash_map::Entry};

use crate::{
    compiler::error::{CompilerError, ErrorReporter},
    lexer::token::{Span, TokenKind},
    parser::ast::{
        Ast, Param,
        expr::{Expr, ExprKind},
        stmt::{Stmt, StmtKind},
    },
    semantic_analysis::symbol::{Symbol, SymbolKind},
    toltype::TolType,
};

pub mod declare_pass;
pub mod symbol;
pub mod type_validator;

pub type SymbolId = usize;

pub struct AnalyzerCtx {
    global_scope: HashMap<String, SymbolId>,
    symbol_table: Vec<Symbol>,
    symbol_scopes: Vec<HashMap<String, SymbolId>>,
}

impl AnalyzerCtx {
    pub fn new() -> Self {
        Self {
            global_scope: HashMap::new(),
            symbol_table: Vec::new(),
            symbol_scopes: Vec::new(),
        }
    }

    pub fn global_scope_mut(&mut self) -> &mut HashMap<String, SymbolId> {
        &mut self.global_scope
    }

    pub fn symbol_table_mut(&mut self) -> &mut Vec<Symbol> {
        &mut self.symbol_table
    }

    pub fn enter_scope(&mut self) {
        self.symbol_scopes.push(HashMap::new())
    }

    pub fn exit_scope(&mut self) {
        self.symbol_scopes.pop();
    }

    pub fn is_currently_in_global_scope(&self) -> bool {
        self.symbol_scopes.is_empty()
    }

    pub fn declare_symbol(
        &mut self,
        name: &str,
        kind: SymbolKind,
        relevant_span: Span,
    ) -> Result<(), CompilerError> {
        let name = name.to_string();
        let scope = if self.is_currently_in_global_scope() {
            &mut self.global_scope
        } else {
            self.symbol_scopes.last_mut().unwrap()
        };

        match scope.entry(name.clone()) {
            Entry::Vacant(entry) => {
                let id = self.symbol_table.len();
                self.symbol_table
                    .push(Symbol::new(name, kind, relevant_span));
                entry.insert(id);
                Ok(())
            }
            Entry::Occupied(entry) => {
                let declared_span = self.symbol_table[*entry.get()].span().into();
                Err(CompilerError::Redeclaration {
                    declared_span,
                    redeclared_span: relevant_span.into(),
                })
            }
        }
    }

    pub fn lookup_symbol(&mut self, symbol_name: &str) -> Option<&Symbol> {
        if self.is_currently_in_global_scope() {
            self.global_scope
                .get(symbol_name)
                .map(|id| &self.symbol_table[*id])
        } else {
            for scope in self.symbol_scopes.iter().rev() {
                match scope.get(symbol_name) {
                    Some(id) => Some(&self.symbol_table[*id]),
                    None => continue,
                };
            }

            None
        }
    }

    pub fn lookup_symbol_from_expr(&mut self, expr: &Expr) -> Option<&Symbol> {
        match expr.kind() {
            ExprKind::Identifier(s) => self.lookup_symbol(s),
            _ => None,
        }
    }
}

pub struct Analyzer {
    ctx: AnalyzerCtx,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            ctx: AnalyzerCtx::new(),
        }
    }

    pub fn analyze(&mut self, mut ast: Ast, error_reporter: &mut ErrorReporter) {
        declare_pass::declare(&ast, &mut self.ctx, error_reporter);
        type_validator::validate_types_in_ast(&mut ast, &mut self.ctx);

        for stmt in ast.iter() {
            self.analyze_stmt(stmt).unwrap_or_else(|e| {
                error_reporter.add_error(e);
            });
        }
    }

    fn analyze_global_scope(&mut self, global_stmts: &[Stmt]) -> Result<(), CompilerError> {
        for stmt in global_stmts {
            self.analyze_global_stmt(stmt)?;
        }

        Ok(())
    }

    fn analyze_global_stmt(&mut self, stmt: &Stmt) -> Result<(), CompilerError> {
        match stmt.kind() {
            StmtKind::AngDapat { .. } => todo!(),
            StmtKind::Paraan {
                ident,
                params,
                return_ty,
                block,
            } => todo!(),
            StmtKind::Habang { .. } => Err(CompilerError::NonGlobalStmtInGlobal {
                stmt_name: "`habang`".to_string(),
                stmt_span: stmt.span().into(),
            }),
            StmtKind::Block { .. } => Err(CompilerError::NonGlobalStmtInGlobal {
                stmt_name: "nag-iisang block".to_string(),
                stmt_span: stmt.span().into(),
            }),
            StmtKind::Kung { .. } => Err(CompilerError::NonGlobalStmtInGlobal {
                stmt_name: "`kung`".to_string(),
                stmt_span: stmt.span().into(),
            }),
            StmtKind::Ibalik { .. } => Err(CompilerError::NonGlobalStmtInGlobal {
                stmt_name: "`ibalik`".to_string(),
                stmt_span: stmt.span().into(),
            }),
            StmtKind::Para { .. } => Err(CompilerError::NonGlobalStmtInGlobal {
                stmt_name: "`para`".to_string(),
                stmt_span: stmt.span().into(),
            }),
            StmtKind::Null => todo!(),
        }
    }

    fn analyze_stmt(&mut self, stmt: &Stmt) -> Result<(), CompilerError> {
        match stmt.kind() {
            StmtKind::AngDapat { .. } => self.analyze_angdapat(stmt),
            StmtKind::Paraan { .. } => todo!(),
            StmtKind::Habang { cond, block } => todo!(),
            StmtKind::Block { stmts } => todo!(),
            StmtKind::Kung { branches } => todo!(),
            StmtKind::Ibalik { rhs } => todo!(),
            StmtKind::Para { bind, iter, block } => todo!(),
            StmtKind::Null => todo!(),
        }
    }

    fn analyze_angdapat(&mut self, angdapat: &Stmt) -> Result<(), CompilerError> {
        let StmtKind::AngDapat {
            is_mut,
            ident,
            ty,
            rhs,
        } = angdapat.kind()
        else {
            unreachable!()
        };

        let is_global = self.ctx.global_scope.contains_key(ident.lexeme());

        // Being global means this statement is already declared in the global scope. We need to
        // check if the current scope we are currently in is not the global scope so that duplicate
        // declarations can be avoided.
        if !is_global || !self.ctx.is_currently_in_global_scope() {
            if let TolType::Unknown = ty {
                panic!("Left hand side of an `ang` or `dapat` statement can't be inferred for now");
            }

            let kind = SymbolKind::Var {
                is_mut: *is_mut,
                ty: ty.to_owned(),
            };
            self.ctx
                .declare_symbol(ident.lexeme(), kind, ident.span())?;
        }

        let rhs_type = self.analyze_expr(rhs)?;
        ty.coerce(&rhs_type).ok_or(CompilerError::TypeMismatch {
            ty1: ty.to_string(),
            ty2: rhs_type.to_string(),
            ty1_span: ident.span().into(),
            ty2_span: rhs.span().into(),
        })?;

        Ok(())
    }

    fn analyze_expr(&mut self, expr: &Expr) -> Result<TolType, CompilerError> {
        match expr.kind() {
            ExprKind::Integer(_) => Ok(TolType::UnsizedInteger),
            ExprKind::Float(_) => Ok(TolType::UnsizedFloat),
            ExprKind::Identifier(_) => self.analyze_ident(expr),
            ExprKind::Char(_) => Ok(TolType::Char),
            ExprKind::Boolean(_) => Ok(TolType::Bool),
            ExprKind::Binary { .. } => self.analyze_binary(expr),
            ExprKind::FnCall { .. } => self.analyze_fncall(expr),
        }
    }

    fn analyze_ident(&mut self, ident: &Expr) -> Result<TolType, CompilerError> {
        let ExprKind::Identifier(id) = ident.kind() else {
            unreachable!()
        };

        let sym = self
            .ctx
            .lookup_symbol(id)
            .ok_or_else(|| CompilerError::UndeclaredSymbol {
                symbol_span: ident.span().into(),
            })?;

        Ok(sym.kind().ty().clone())
    }

    fn analyze_binary(&mut self, binary: &Expr) -> Result<TolType, CompilerError> {
        let ExprKind::Binary { left, op, right } = binary.kind() else {
            unreachable!()
        };

        match op.kind() {
            TokenKind::PlusEqual
            | TokenKind::MinusEqual
            | TokenKind::StarEqual
            | TokenKind::SlashEqual
            | TokenKind::Equal
            | TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash => {
                let left_ty = self.analyze_expr(left)?;
                let right_ty = self.analyze_expr(right)?;
                left_ty
                    .coerce(&right_ty)
                    .ok_or(CompilerError::TypeMismatchInExpr {
                        ty1: left_ty.to_string(),
                        ty2: right_ty.to_string(),
                        expr_span: binary.span().into(),
                    })
            }
            TokenKind::PipePipe | TokenKind::AmperAmper => {
                let left_ty = self.analyze_expr(left)?;
                let right_ty = self.analyze_expr(right)?;
                let mut errors = Vec::new();

                if left_ty != TolType::Bool {
                    errors.push(CompilerError::UnexpectedType {
                        expected: TolType::Bool.to_string(),
                        found: left_ty.to_string(),
                        expr_span: left.span().into(),
                    });
                }

                if right_ty != TolType::Bool {
                    errors.push(CompilerError::UnexpectedType {
                        expected: TolType::Bool.to_string(),
                        found: right_ty.to_string(),
                        expr_span: right.span().into(),
                    });
                }

                if !errors.is_empty() {
                    return Err(CompilerError::RelatedErrors { errors });
                }

                Ok(TolType::Bool)
            }
            TokenKind::EqualEqual
            | TokenKind::BangEqual
            | TokenKind::Less
            | TokenKind::Great
            | TokenKind::LessEqual
            | TokenKind::GreatEqual => {
                let left_ty = self.analyze_expr(left)?;
                let right_ty = self.analyze_expr(right)?;
                let mut errors = Vec::new();

                if !left_ty.is_numeric() {
                    errors.push(CompilerError::UnexpectedType {
                        expected: "numerong tipo".to_string(),
                        found: left_ty.to_string(),
                        expr_span: left.span().into(),
                    });
                }

                if !right_ty.is_numeric() {
                    errors.push(CompilerError::UnexpectedType {
                        expected: "numerong tipo".to_string(),
                        found: right_ty.to_string(),
                        expr_span: right.span().into(),
                    });
                }

                if !errors.is_empty() {
                    return Err(CompilerError::RelatedErrors { errors });
                }

                Ok(TolType::Bool)
            }
            _ => unreachable!(),
        }
    }

    fn analyze_fncall(&mut self, expr: &Expr) -> Result<TolType, CompilerError> {
        let ExprKind::FnCall { callee, args } = expr.kind() else {
            unreachable!()
        };

        if !callee.is_callable() {
            return Err(CompilerError::NonCallableValue {
                callee_span: callee.span().into(),
            });
        }

        let sym =
            self.ctx
                .lookup_symbol_from_expr(callee)
                .ok_or(CompilerError::UndeclaredSymbol {
                    symbol_span: callee.span().into(),
                })?;

        match sym.kind().clone() {
            SymbolKind::Fn { ret_ty, params } => {
                self.check_call(&params, args)?;

                Ok(ret_ty)
            }
            SymbolKind::Var { .. } => Err(CompilerError::CallingNonFunction {
                callee_span: callee.span().into(),
                declared_span: sym.span().into(),
            }),
        }
    }

    fn check_call(&mut self, params: &[Param], args: &[Expr]) -> Result<(), CompilerError> {
        for (param, arg) in params.iter().zip(args) {
            let arg_ty = self.analyze_expr(arg)?;
            param
                .ty()
                .coerce(&arg_ty)
                .ok_or(CompilerError::TypeMismatch {
                    ty1: param.ty().to_string(),
                    ty2: arg_ty.to_string(),
                    ty1_span: param.span().into(),
                    ty2_span: arg.span().into(),
                })?;
        }

        Ok(())
    }
}
