use std::{
    collections::{HashMap, hash_map::Entry},
    mem,
};

use miette::LabeledSpan;

use crate::{
    compiler::{
        contexts::{CurrentCompilationCtx, GlobalCompilerCtx},
        error::CompilerError,
    },
    lexer::token::{Span, Token, TokenKind},
    parser::ast::{
        Param,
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

#[derive(Default)]
pub struct AnalyzerCtx {
    global_scope: HashMap<String, SymbolId>,
    symbol_table: Vec<Symbol>,
    symbol_scopes: Vec<HashMap<String, SymbolId>>,
    fn_ret_types: Vec<TolType>,
}

impl AnalyzerCtx {
    pub fn new() -> Self {
        Self {
            global_scope: HashMap::new(),
            symbol_table: Vec::new(),
            symbol_scopes: Vec::new(),
            fn_ret_types: vec![TolType::Unknown],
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
                    Some(id) => return Some(&self.symbol_table[*id]),
                    None => continue,
                };
            }

            self.global_scope
                .get(symbol_name)
                .map(|id| &self.symbol_table[*id])
        }
    }

    pub fn lookup_symbol_from_expr(&mut self, expr: &Expr) -> Option<&Symbol> {
        match expr.kind() {
            ExprKind::Identifier(s) => self.lookup_symbol(s),
            _ => None,
        }
    }

    /// Returns true if there is no need to declare the symbol. This check needs
    /// to be done before each statement that can be in the global scope because
    /// the declaration pass declares global symbols beforehand.
    pub fn is_already_declared_as_global(&self, symbol_name: &str) -> bool {
        self.global_scope.contains_key(symbol_name) && self.is_currently_in_global_scope()
    }

    /// Changes current function return type into a new one
    pub fn change_return_type(&mut self, ret_ty: &TolType) {
        self.fn_ret_types.push(ret_ty.clone());
    }

    /// Resets the current expected return type to the previous one
    pub fn reset_return_type(&mut self) {
        self.fn_ret_types.pop();
    }

    pub fn current_fn_return_type(&self) -> &TolType {
        self.fn_ret_types.last().unwrap_or(&TolType::Unknown)
    }
}

pub struct Analyzer<'ctx, 'gctx> {
    ctx: AnalyzerCtx,
    compiler_ctx: &'ctx mut CurrentCompilationCtx,
    global_ctx: &'gctx mut GlobalCompilerCtx,
}

impl<'ctx, 'gctx> Analyzer<'ctx, 'gctx> {
    pub fn new(
        compiler_ctx: &'ctx mut CurrentCompilationCtx,
        global_ctx: &'gctx mut GlobalCompilerCtx,
    ) -> Self {
        Self {
            ctx: AnalyzerCtx::new(),
            compiler_ctx,
            global_ctx,
        }
    }

    pub fn analyze(&mut self) {
        let mut ast = mem::take(self.compiler_ctx.ast_mut());
        declare_pass::declare(&ast, &mut self.ctx, self.compiler_ctx.error_reporter_mut());
        type_validator::validate_types_in_ast(&mut ast, &mut self.ctx, self.global_ctx);

        for stmt in ast.iter_mut() {
            self.analyze_stmt(stmt).unwrap_or_else(|e| {
                self.compiler_ctx.error_reporter_mut().add_error(e);
            });
        }

        self.compiler_ctx.set_ast(ast);
    }

    pub fn ctx(&mut self) -> &mut AnalyzerCtx {
        &mut self.ctx
    }

    fn analyze_stmt(&mut self, stmt: &mut Stmt) -> Result<(), CompilerError> {
        match stmt.kind() {
            StmtKind::AngDapat { .. } => self.analyze_angdapat(stmt),
            StmtKind::Paraan { .. } => self.analyze_paraan(stmt),
            StmtKind::Habang { .. } => self.analyze_habang(stmt),
            StmtKind::Block { .. } => self.analyze_block(stmt),
            StmtKind::Kung { .. } => self.analyze_kung(stmt),
            StmtKind::Ibalik { .. } => self.analyze_ibalik(stmt),
            StmtKind::Para { .. } => todo!("Cannot analyze `para` statement yet, don't use them"),
            StmtKind::Null => Ok(()),
        }
    }

    fn analyze_angdapat(&mut self, angdapat: &mut Stmt) -> Result<(), CompilerError> {
        let StmtKind::AngDapat {
            is_mut,
            ident,
            ty,
            rhs,
        } = angdapat.kind_mut()
        else {
            unreachable!()
        };

        if !self.ctx.is_already_declared_as_global(ident.lexeme()) {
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

        let mut rhs_type = self.analyze_expr(rhs)?;
        println!("rhs_type: {rhs_type}");
        if !ty.coerce_mut(&mut rhs_type) {
            return Err(CompilerError::TypeMismatch {
                ty1: ty.to_string(),
                ty2: rhs_type.to_string(),
                ty1_span: ident.span().into(),
                ty2_span: rhs.span().into(),
            });
        }
        rhs.set_ty(rhs_type);

        Ok(())
    }

    fn analyze_paraan(&mut self, paraan: &mut Stmt) -> Result<(), CompilerError> {
        let StmtKind::Paraan {
            ident,
            params,
            return_ty,
            block,
        } = paraan.kind_mut()
        else {
            unreachable!()
        };

        if !self.ctx.is_already_declared_as_global(ident.lexeme()) {
            let kind = SymbolKind::Fn {
                ret_ty: return_ty.clone(),
                params: params.clone(),
            };
            self.ctx
                .declare_symbol(ident.lexeme(), kind, ident.span())?;
        }

        self.ctx.change_return_type(return_ty);
        self.ctx.enter_scope(); // Enter params scope
        self.analyze_params(params)?;
        self.analyze_block(block)?;
        self.ctx.exit_scope(); // Exit params scope
        self.ctx.reset_return_type();

        Ok(())
    }

    fn analyze_params(&mut self, params: &[Param]) -> Result<(), CompilerError> {
        for param in params {
            let kind = SymbolKind::Var {
                is_mut: true,
                ty: param.ty().clone(),
            };
            self.ctx
                .declare_symbol(param.ident().lexeme(), kind, param.ident().span())?;
        }

        Ok(())
    }

    fn analyze_habang(&mut self, habang: &mut Stmt) -> Result<(), CompilerError> {
        let StmtKind::Habang { cond, block } = habang.kind_mut() else {
            unreachable!()
        };

        let cond_ty = self.analyze_expr(cond)?;
        if cond_ty != TolType::Bool {
            return Err(CompilerError::UnexpectedType {
                expected: TolType::Bool.to_string(),
                found: cond_ty.to_string(),
                expr_span: cond.span().into(),
            });
        }
        self.analyze_block(block)?;

        Ok(())
    }

    fn analyze_kung(&mut self, kung: &mut Stmt) -> Result<(), CompilerError> {
        let StmtKind::Kung { branches } = kung.kind_mut() else {
            unreachable!()
        };

        let branches_len = branches.len();
        for (i, branch) in branches.iter_mut().enumerate() {
            let is_at_last = i == branches_len - 1;
            match branch.cond_mut() {
                Some(cond) => {
                    let cond_ty = self.analyze_expr(cond)?;
                    if cond_ty != TolType::Bool {
                        return Err(CompilerError::UnexpectedType {
                            expected: TolType::Bool.to_string(),
                            found: cond_ty.to_string(),
                            expr_span: cond.span().into(),
                        });
                    }
                }
                None => {
                    if !is_at_last {
                        return Err(CompilerError::NoCondOnNonLastKungBranch {
                            kungdi_span: branch.span().into(),
                        });
                    }
                }
            }

            self.analyze_block(branch.block_mut())?;
        }

        Ok(())
    }

    fn analyze_ibalik(&mut self, ibalik: &mut Stmt) -> Result<(), CompilerError> {
        let StmtKind::Ibalik { rhs } = ibalik.kind_mut() else {
            unreachable!()
        };

        let fn_return_type = self.ctx.current_fn_return_type().clone();
        match rhs {
            Some(ex) => {
                let ex_ty = self.analyze_expr(ex)?;
                if let TolType::Unknown = fn_return_type {
                    return Err(CompilerError::NonGlobalStmtInGlobal {
                        stmt_name: "`return`".to_string(),
                        stmt_span: ibalik.span().into(),
                    });
                }

                fn_return_type
                    .coerce(&ex_ty)
                    .ok_or(CompilerError::UnexpectedType {
                        expected: fn_return_type.to_string(),
                        found: ex_ty.to_string(),
                        expr_span: ex.span().into(),
                    })?;
            }
            None => {
                if fn_return_type != TolType::Void {
                    return Err(CompilerError::UnexpectedType {
                        expected: fn_return_type.to_string(),
                        found: TolType::Void.to_string(),
                        expr_span: ibalik.span().into(),
                    });
                }
            }
        }

        Ok(())
    }

    fn analyze_block(&mut self, block: &mut Stmt) -> Result<(), CompilerError> {
        let StmtKind::Block { stmts } = block.kind_mut() else {
            unreachable!()
        };

        self.ctx.enter_scope();

        for stmt in stmts {
            self.analyze_stmt(stmt)?;
        }

        self.ctx.exit_scope();

        Ok(())
    }

    // Analyzes expression, provide type for the expression node, and returns that type
    fn analyze_expr(&mut self, expr: &mut Expr) -> Result<TolType, CompilerError> {
        match expr.kind() {
            ExprKind::Integer(_) => {
                let ty = TolType::UnsizedInteger;
                expr.set_ty(ty.clone());
                Ok(ty)
            }
            ExprKind::Float(_) => {
                let ty = TolType::UnsizedFloat;
                expr.set_ty(ty.clone());
                Ok(ty)
            }
            ExprKind::Identifier(_) => self.analyze_ident(expr),
            ExprKind::Char(_) => {
                let ty = TolType::Char;
                expr.set_ty(ty.clone());
                Ok(ty)
            }
            ExprKind::Boolean(_) => {
                let ty = TolType::Bool;
                expr.set_ty(ty.clone());
                Ok(ty)
            }
            ExprKind::Binary { .. } => self.analyze_binary(expr),
            ExprKind::Unary { .. } => self.analyze_unary(expr),
            ExprKind::FnCall { .. } => self.analyze_fncall(expr),
            ExprKind::ArrayLit(_) => Err(CompilerError::Custom {
                error_msg: "Ang array ([...]) ay hindi muna pinapayagan gamitin sa ngayon"
                    .to_string(),
                labels: vec![LabeledSpan::new(
                    Some("Tanggalin muna ito".to_string()),
                    expr.span_ref().start,
                    expr.span_ref().end - expr.span_ref().start,
                )],
                help: None,
            }),
        }
    }

    fn analyze_ident(&mut self, ident: &mut Expr) -> Result<TolType, CompilerError> {
        let ExprKind::Identifier(id) = ident.kind() else {
            unreachable!()
        };

        let sym = self
            .ctx
            .lookup_symbol(id)
            .ok_or(CompilerError::UndeclaredSymbol {
                symbol_span: ident.span().into(),
            })?;

        let ty = sym.kind().ty().clone();
        ident.set_ty(ty.clone());

        Ok(ty)
    }

    fn analyze_binary(&mut self, binary: &mut Expr) -> Result<TolType, CompilerError> {
        let ExprKind::Binary { left, op, right } = binary.kind_mut() else {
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
                let ty = left_ty
                    .coerce(&right_ty)
                    .ok_or(CompilerError::TypeMismatchInExpr {
                        ty1: left_ty.to_string(),
                        ty2: right_ty.to_string(),
                        expr_span: binary.span().into(),
                    })?;
                binary.set_ty(ty.clone());
                Ok(ty)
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

                let ty = TolType::Bool;
                binary.set_ty(ty.clone());
                Ok(ty)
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

                let ty = TolType::Bool;
                binary.set_ty(ty.clone());
                Ok(ty)
            }
            _ => unreachable!(),
        }
    }

    fn analyze_unary(&mut self, unary: &mut Expr) -> Result<TolType, CompilerError> {
        let ExprKind::Unary { op, rhs } = unary.kind_mut() else {
            unreachable!()
        };

        let rhs_span = rhs.span();
        let rhs_type = self.analyze_expr(rhs)?;
        let ty = match op.kind() {
            TokenKind::Amper => TolType::Pointer(Box::new(rhs_type)),
            TokenKind::Star => {
                if !matches!(rhs_type, TolType::Pointer(_)) {
                    return Err(CompilerError::UnexpectedType {
                        expected: "pointer (*T)".to_string(),
                        found: rhs_type.to_string(),
                        expr_span: rhs_span.into(),
                    });
                }

                if let TolType::Pointer(p) = rhs_type {
                    *p
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };

        unary.set_ty(ty.clone());
        Ok(ty)
    }

    fn analyze_fncall(&mut self, expr: &mut Expr) -> Result<TolType, CompilerError> {
        let ExprKind::FnCall { callee, args } = expr.kind_mut() else {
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
            SymbolKind::Fn { ret_ty, mut params } => {
                let params_span_start = sym.span_ref().start; // Name of the function
                let params_span_end = if params.is_empty() {
                    sym.span_ref().end
                } else {
                    params.last().unwrap().span_ref().end
                };

                let args_span_start = callee.span_ref().start;
                let args_span_end = if args.is_empty() {
                    callee.span_ref().end
                } else {
                    args.last().unwrap().span_ref().end
                };
                self.check_call(
                    &mut params,
                    args,
                    params_span_start..params_span_end,
                    args_span_start..args_span_end,
                )?;

                expr.set_ty(ret_ty.clone());
                Ok(ret_ty)
            }
            SymbolKind::Var { .. } => Err(CompilerError::CallingNonFunction {
                callee_span: callee.span().into(),
                declared_span: sym.span().into(),
            }),
        }
    }

    fn check_call(
        &mut self,
        params: &mut [Param],
        args: &mut [Expr],
        params_span: Span,
        args_span: Span,
    ) -> Result<(), CompilerError> {
        if params.len() != args.len() {
            return Err(CompilerError::ParamsArgsCountMismatch {
                param_len: params.len(),
                arg_len: args.len(),
                params_span: params_span.into(),
                args_span: args_span.into(),
            });
        }

        for (param, arg) in params.iter_mut().zip(args) {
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
