use ustr::Ustr;

use crate::input::{
    Error, Sp, Span, Spanned,
    ast1::{
        function::FnParams,
        path::Path,
        pattern::Pat,
        stmt::StmtBlock,
        type_::{AccessLetMut, Type},
    },
    parsing::{Parse, Parser, Speculate, expect_end, peek_leaf, peek_paren},
    pretty::{Pretty, Printer},
    tokens::{Delimiter, Token},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprId(u32);

#[derive(Debug, Default)]
pub struct ExprArena {
    exprs: Vec<Expr>,
    spans: Vec<Span>,
}

impl ExprArena {
    pub fn alloc(&mut self, expr: Expr) -> ExprId {
        let id = ExprId(u32::try_from(self.exprs.len()).expect("more than u32::MAX exprs"));
        self.spans.push(expr.span_with_arena(self));
        self.exprs.push(expr);
        id
    }

    pub fn span(&self, id: ExprId) -> Span {
        self.spans[id.0 as usize]
    }

    pub fn expr(&self, id: ExprId) -> &Expr {
        &self.exprs[id.0 as usize]
    }
}

impl std::ops::Index<ExprId> for ExprArena {
    type Output = Expr;

    fn index(&self, id: ExprId) -> &Expr {
        self.expr(id)
    }
}

#[derive(Debug)]
pub enum Expr {
    Variable(Path),
    Field(ExprId, Sp<Ustr>),

    /// `(expr)`: kept so spans and diagnostics cover the parentheses.
    Group(ExprId, Span),
    StmtBlock(StmtBlock),

    Borrow(Span, AccessLetMut, ExprId),

    Call(CallExpr),
    /// `new [let|mut ...] [(in expr)] <call>`
    NewExpr {
        span: Span,
        access: Option<AccessLetMut>,
        in_expr: Option<ExprId>,
        call: CallExpr,
    },

    As(ExprId, AsTarget),

    If(If),

    BoolAnd(ExprId, ExprId),
    BoolOr(ExprId, ExprId),

    MutAssign(ExprId, ExprId),  // =
    MetaAssign(ExprId, ExprId), // &=
}

#[derive(Debug)]
pub enum CallExprCall {
    Method(ExprId, Sp<Ustr>, FnParams),
    Function(Path, FnParams),
}

#[derive(Debug)]
pub enum CallExprFinalHandling {
    None,
    CatchUnsafe,
    BubbleUp,
}

#[derive(Debug)]
pub struct SingleCatch {
    pub pat: Pat,
    pub block: StmtBlock,
}

#[derive(Debug)]
pub struct CallExpr {
    pub span: Span,
    pub call: CallExprCall,
    pub catches: Vec<SingleCatch>,
    pub final_catch: CallExprFinalHandling,
}

impl Spanned for CallExpr {
    fn span(&self) -> Span {
        self.span
    }
}

impl CallExpr {
    fn continue_parse_method(p: &mut Parser, expr: Expr, name: Sp<Ustr>) -> Option<Self> {
        let fn_params: FnParams = p.parse()?;
        let mut span = Span::new(
            expr.span_with_arena(p.expr_arena()).start,
            fn_params.span().end,
        );

        let call = CallExprCall::Method(p.expr_arena_mut().alloc(expr), name, fn_params);

        let mut catches = Vec::new();
        while p.eat(Token::KwCatch) {
            if p.peek_token(Token::KwUnsafe) {
                break;
            }

            let pat = p.parse()?;
            let block: StmtBlock = p.parse()?;

            span.end = block.span().end;
            catches.push(SingleCatch { pat, block });
        }

        let final_catch = match peek_leaf(p) {
            Some(Token::BubbleUp) => {
                span.end = p.expect(Token::BubbleUp)?.end;
                CallExprFinalHandling::BubbleUp
            }
            Some(Token::KwUnsafe) => {
                p.expect(Token::KwUnsafe)?;
                span.end = p.expect(Token::KwCatchBang)?.end;
                CallExprFinalHandling::CatchUnsafe
            }
            _ => CallExprFinalHandling::None,
        };

        Some(Self {
            span,
            call,
            catches,
            final_catch,
        })
    }

    fn continue_parse_function(p: &mut Parser, path: Path) -> Option<Self> {
        let fn_params: FnParams = p.parse()?;
        let mut span = Span::new(path.span().start, fn_params.span().end);

        let call = CallExprCall::Function(path, fn_params);

        let mut catches = Vec::new();
        while p.eat(Token::KwCatch) {
            let pat = p.parse()?;
            let block: StmtBlock = p.parse()?;

            span.end = block.span().end;
            catches.push(SingleCatch { pat, block });
        }

        let final_catch = match peek_leaf(p) {
            Some(Token::BubbleUp) => {
                span.end = p.expect(Token::BubbleUp)?.end;
                CallExprFinalHandling::BubbleUp
            }
            Some(Token::KwUnsafe) => {
                p.expect(Token::KwUnsafe)?;
                span.end = p.expect(Token::KwCatchBang)?.end;
                CallExprFinalHandling::CatchUnsafe
            }
            _ => CallExprFinalHandling::None,
        };

        Some(Self {
            span,
            call,
            catches,
            final_catch,
        })
    }
}

impl Pretty for CallExpr {
    fn fmt_pretty(&self, p: &mut Printer) {
        match &self.call {
            CallExprCall::Method(left, name, params) => {
                p.text("(");
                p.scoped(|p2| p2.expr_arena().expr(*left).fmt_pretty(p2));
                p.text(").");
                p.text(name.as_str());
                params.fmt_pretty(p);
            }
            CallExprCall::Function(path, params) => {
                path.fmt_pretty(p);
                params.fmt_pretty(p);
            }
        }

        for catch in &self.catches {
            p.text(" catch ");
            catch.pat.fmt_pretty(p);
            p.text(" ");
            catch.block.fmt_pretty(p);
        }

        match &self.final_catch {
            CallExprFinalHandling::BubbleUp => p.text(" ?"),
            CallExprFinalHandling::CatchUnsafe => p.text(" unsafe catch!"),
            CallExprFinalHandling::None => {}
        }
    }
}

impl Parse for Expr {
    fn parse(p: &mut Parser) -> Option<Self> {
        Self::parse_bp(p, 0)
    }
}

impl Expr {
    fn parse_bp(p: &mut Parser, min_bp: u8) -> Option<Self> {
        let mut lhs = Self::parse_prefix(p)?;

        while let Some(op) = peek_leaf(p).and_then(InfixOp::from_token) {
            let (l_bp, r_bp) = op.binding_power();

            if l_bp < min_bp {
                break;
            }

            p.expect(op.token())?;

            lhs = match op {
                InfixOp::As => Self::As(p.expr_arena_mut().alloc(lhs), p.parse()?),
                _ => {
                    let rhs_expr = Self::parse_bp(p, r_bp)?;
                    let rhs = p.expr_arena_mut().alloc(rhs_expr);
                    let lhs = p.expr_arena_mut().alloc(lhs);
                    match op {
                        InfixOp::MutAssign => Self::MutAssign(lhs, rhs),
                        InfixOp::MetaAssign => Self::MetaAssign(lhs, rhs),
                        InfixOp::Or => Self::BoolOr(lhs, rhs),
                        InfixOp::And => Self::BoolAnd(lhs, rhs),
                        InfixOp::As => unreachable!(),
                    }
                }
            };
        }

        Some(lhs)
    }

    /// primary ( `.ident` | `.ident(args)` | `?` | `catch pat {..}` | `unsafe catch!` )*
    fn parse_postfix(p: &mut Parser) -> Option<Self> {
        let mut expr = Self::parse_primary(p)?;

        #[expect(clippy::while_let_loop)]
        loop {
            match peek_leaf(p) {
                Some(Token::MemberSep) => {
                    p.expect(Token::MemberSep)?;
                    let name_span = p.expect(Token::Ident)?;
                    let name = p.intern(name_span);

                    expr = if peek_paren(p) {
                        Self::Call(CallExpr::continue_parse_method(p, expr, name)?)
                    } else {
                        Self::Field(p.expr_arena_mut().alloc(expr), name)
                    };
                }
                _ => break,
            }
        }

        Some(expr)
    }

    fn parse_prefix(p: &mut Parser) -> Option<Self> {
        match peek_leaf(p) {
            Some(Token::KwLet | Token::KwMut) => {
                let access: AccessLetMut = p.parse()?;
                let expr: Expr = p.parse()?;
                let span = Span::new(
                    access.span().start,
                    expr.span_with_arena(p.expr_arena()).end,
                );
                Some(Self::Borrow(span, access, p.expr_arena_mut().alloc(expr)))
            }
            _ => Self::parse_postfix(p),
        }
    }

    fn parse_primary(p: &mut Parser) -> Option<Self> {
        if StmtBlock::speculate(p) {
            return Some(Self::StmtBlock(p.parse()?));
        }

        if peek_paren(p) {
            let (inner, span) = p.expect_delims(Delimiter::Paren, |p| {
                let e = Expr::parse(p)?;
                expect_end(p, "parenthesised expression")?;
                Some(e)
            })?;
            return Some(Self::Group(p.expr_arena_mut().alloc(inner?), span));
        }

        match peek_leaf(p) {
            Some(Token::KwNew) => return Self::parse_new(p),
            Some(Token::KwIf) => return Some(Self::If(p.parse()?)),
            _ => {}
        }

        if Path::speculate(p) {
            let path: Path = p.parse()?;
            return Some(if peek_paren(p) {
                Self::Call(CallExpr::continue_parse_function(p, path)?)
            } else {
                Self::Variable(path)
            });
        }

        p.add_ouch(Error::ouch("expected an expression", p.span()));
        None
    }

    /// `new [access] [(in expr)] call`
    fn parse_new(p: &mut Parser) -> Option<Self> {
        let start = p.expect(Token::KwNew)?.start;

        let access = if AccessLetMut::speculate(p) {
            Some(p.parse()?)
        } else {
            None
        };

        let in_expr = if peek_paren(p) {
            let (inner, _) = p.expect_delims(Delimiter::Paren, |p| {
                p.expect(Token::KwIn)?;
                let e = Expr::parse(p)?;
                expect_end(p, "`in` expression")?;
                Some(e)
            })?;
            Some(p.expr_arena_mut().alloc(inner?))
        } else {
            None
        };

        let call = Self::parse_postfix(p)?;
        let Self::Call(call) = call else {
            p.add_ouch(Error::ouch(
                "`new` must be followed by a function or method call",
                call.span_with_arena(p.expr_arena()),
            ));
            return None;
        };

        Some(Self::NewExpr {
            span: Span::new(start, call.span().end),
            access,
            in_expr,
            call,
        })
    }

    pub fn span_with_arena(&self, arena: &ExprArena) -> Span {
        match self {
            Expr::Group(_, span) => *span,
            Expr::StmtBlock(block) => block.span(),
            Expr::Borrow(span, _, _) => *span,
            Expr::Variable(p) => p.span(),
            Expr::Field(l, field) => (arena.span(*l).start..field.span().end).into(),
            Expr::Call(c) => c.span(),
            Expr::NewExpr { span, .. } => *span,
            Expr::As(l, t) => (arena.span(*l).start..t.span().end).into(),
            Expr::If(if_expr) => if_expr.span(),
            Expr::BoolAnd(l, r)
            | Expr::BoolOr(l, r)
            | Expr::MutAssign(l, r)
            | Expr::MetaAssign(l, r) => (arena.span(*l).start..arena.span(*r).end).into(),
        }
    }
}

impl Pretty for Expr {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Expr::StmtBlock(block) => block.fmt_pretty(p),
            Expr::Group(expr, _) => {
                p.text("(");
                p.scoped(|p2| p2.expr_arena().expr(*expr).fmt_pretty(p2));
                p.text(")");
            }
            Expr::Borrow(_, access, expr) => {
                access.fmt_pretty(p);
                p.text(" (");
                p.scoped(|p2| p2.expr_arena().expr(*expr).fmt_pretty(p2));
                p.text(")");
            }
            Expr::Variable(path) => path.fmt_pretty(p),
            Expr::Field(expr, f) => {
                p.text("(");
                p.scoped(|p2| p2.expr_arena().expr(*expr).fmt_pretty(p2));
                p.text(").");
                p.text(f.as_str());
            }
            Expr::Call(call_expr) => call_expr.fmt_pretty(p),
            Expr::NewExpr {
                access,
                in_expr,
                call,
                ..
            } => {
                p.text("new ");

                if let Some(access) = access {
                    access.fmt_pretty(p);
                }

                if let Some(in_expr) = in_expr {
                    p.text(" (");
                    p.scoped(|p2| {
                        p2.text("in");
                        p2.newline();
                        p2.expr_arena().expr(*in_expr).fmt_pretty(p2);
                    });
                    p.text(") ");
                }

                call.fmt_pretty(p);
            }
            Expr::As(expr, as_target) => {
                p.expr_arena().expr(*expr).fmt_pretty(p);
                p.text(" as ");
                as_target.fmt_pretty(p);
            }
            Expr::If(if_expr) => if_expr.fmt_pretty(p),
            Expr::BoolAnd(l, r) => {
                p.text("(");
                p.scoped(|p2| {
                    p2.expr_arena().expr(*l).fmt_pretty(p2);
                    p2.newline();
                    p2.text("&&");
                    p2.newline();
                    p2.expr_arena().expr(*r).fmt_pretty(p2);
                });
                p.text(")");
            }
            Expr::BoolOr(l, r) => {
                p.text("(");
                p.scoped(|p2| {
                    p2.expr_arena().expr(*l).fmt_pretty(p2);
                    p2.newline();
                    p2.text("||");
                    p2.newline();
                    p2.expr_arena().expr(*r).fmt_pretty(p2);
                });
                p.text(")");
            }
            Expr::MutAssign(l, r) => {
                p.text("(");
                p.scoped(|p2| {
                    p2.expr_arena().expr(*l).fmt_pretty(p2);
                    p2.newline();
                    p2.text("=");
                    p2.newline();
                    p2.expr_arena().expr(*r).fmt_pretty(p2);
                });
                p.text(")");
            }
            Expr::MetaAssign(l, r) => {
                p.text("(");
                p.scoped(|p2| {
                    p2.expr_arena().expr(*l).fmt_pretty(p2);
                    p2.newline();
                    p2.text("&=");
                    p2.newline();
                    p2.expr_arena().expr(*r).fmt_pretty(p2);
                });
                p.text(")");
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InfixOp {
    MutAssign,  // =
    MetaAssign, // &=
    Or,         // ||
    And,        // &&
    As,         // as <type>
}

impl InfixOp {
    fn from_token(tok: Token) -> Option<Self> {
        Some(match tok {
            Token::MutAssign => Self::MutAssign,
            Token::ZerAssign => Self::MetaAssign,
            Token::BoolOr => Self::Or,
            Token::BoolAnd => Self::And,
            Token::KwAs => Self::As,
            _ => return None,
        })
    }

    fn token(self) -> Token {
        match self {
            Self::MutAssign => Token::MutAssign,
            Self::MetaAssign => Token::ZerAssign,
            Self::Or => Token::BoolOr,
            Self::And => Token::BoolAnd,
            Self::As => Token::KwAs,
        }
    }

    /// (left binding power, right binding power).
    fn binding_power(self) -> (u8, u8) {
        match self {
            Self::MutAssign | Self::MetaAssign => (2, 1), // right-assoc
            Self::Or => (3, 4),
            Self::And => (5, 6),
            Self::As => (7, 8),
        }
    }
}

#[derive(Debug)]
pub enum AsTarget {
    Type(Type),
}

impl Spanned for AsTarget {
    fn span(&self) -> Span {
        match self {
            Self::Type(ty) => ty.span(),
        }
    }
}

impl Parse for AsTarget {
    fn parse(p: &mut Parser) -> Option<Self> {
        Some(Self::Type(p.parse()?))
    }
}

impl Pretty for AsTarget {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Type(t) => t.fmt_pretty(p),
        }
    }
}

#[derive(Debug)]
pub struct If {
    span: Span,
    cond: ExprId,
    then_block: StmtBlock,
    else_branch: Option<Box<ElseBranch>>,
}

impl Spanned for If {
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for If {
    fn parse(p: &mut Parser) -> Option<Self> {
        let start = p.expect(Token::KwIf)?.start;

        let cond = p.parse()?;
        let cond = p.expr_arena_mut().alloc(cond);
        let then_block: StmtBlock = p.parse()?;
        let mut end = then_block.span().end;

        let else_branch = if p.peek_token(Token::KwElse) {
            let else_token = p.expect(Token::KwElse)?;
            let branch = if peek_leaf(p) == Some(Token::KwIf) {
                ElseBranch::new_elif(else_token, p.parse()?)
            } else {
                ElseBranch::new_else(else_token, p.parse()?)
            };
            end = branch.span().end;
            Some(Box::new(branch))
        } else {
            None
        };

        Some(Self {
            span: Span::new(start, end),
            cond,
            then_block,
            else_branch,
        })
    }
}

impl Pretty for If {
    fn fmt_pretty(&self, p: &mut Printer) {
        p.text("if (");
        p.expr_arena().expr(self.cond).fmt_pretty(p);
        p.text(") ");
        self.then_block.fmt_pretty(p);

        if let Some(else_branch) = &self.else_branch {
            p.text(" else ");
            match else_branch.as_ref() {
                ElseBranch::If(_, if_expr) => if_expr.fmt_pretty(p),
                ElseBranch::Block(_, block) => block.fmt_pretty(p),
            }
        }
    }
}

#[derive(Debug)]
pub enum ElseBranch {
    If(Span, Box<If>),
    Block(Span, StmtBlock),
}

impl ElseBranch {
    pub fn new_elif(else_token: Span, if_expr: If) -> Self {
        Self::If(
            Span::new(else_token.start, if_expr.span().end),
            Box::new(if_expr),
        )
    }

    pub fn new_else(else_token: Span, else_block: StmtBlock) -> Self {
        Self::Block(
            Span::new(else_token.start, else_block.span().end),
            else_block,
        )
    }
}

impl Spanned for ElseBranch {
    fn span(&self) -> Span {
        match self {
            Self::If(span, _) | Self::Block(span, _) => *span,
        }
    }
}
