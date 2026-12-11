use logos::Span;
use ustr::Ustr;

use crate::input::{
    Error, Sp, Spanned,
    ast::{
        function::FnParams,
        path::Path,
        pattern::Pat,
        stmt::StmtBlock,
        type_::{AccessLetMut, Type},
    },
    parsing::{Parse, Parser, Speculate, expect_end, peek_leaf, peek_paren},
    tokens::{Delimiter, Token},
};

#[derive(Debug)]
pub enum Expr {
    Variable(Path),
    /// `(expr)`: kept so spans and diagnostics cover the parentheses.
    Group(Box<Expr>, Span),
    Field(Box<Expr>, Sp<Ustr>),
    Method(Box<Expr>, Sp<Ustr>, FnParams),
    Function(Path, FnParams),

    /// `expr?`. The span is that of the `?`.
    BubbleUp(Box<Expr>, Span),
    /// `expr catch pat { ... }`
    Catch {
        expr: Box<Expr>,
        pat: Pat,
        block: StmtBlock,
    },
    /// `expr unsafe catch!`. The span covers `unsafe catch!`.
    CatchUnsafe(Box<Expr>, Span),

    /// `new [let|mut ...] [(in expr)] <call>`
    NewExpr {
        span: Span,
        access: Option<AccessLetMut>,
        in_expr: Option<Box<Expr>>,
        call: Box<Expr>,
    },

    As(Box<Expr>, AsTarget),

    If {
        span: Span,
        cond: Box<Expr>,
        then_block: StmtBlock,
        else_branch: Option<Box<ElseBranch>>,
    },

    BoolAnd(Box<Expr>, Box<Expr>),
    BoolOr(Box<Expr>, Box<Expr>),

    MutAssign(Box<Expr>, Box<Expr>),  // =
    MetaAssign(Box<Expr>, Box<Expr>), // &=
}

impl Parse for Expr {
    fn parse(p: &mut Parser) -> Option<Self> {
        Self::parse_bp(p, 0)
    }
}

impl Expr {
    fn parse_bp(p: &mut Parser, min_bp: u8) -> Option<Self> {
        let mut lhs = Self::parse_postfix(p)?;

        while let Some(op) = peek_leaf(p).and_then(InfixOp::from_token) {
            let (l_bp, r_bp) = op.binding_power();

            if l_bp < min_bp {
                break;
            }

            p.expect(op.token())?;

            lhs = match op {
                InfixOp::As => Self::As(Box::new(lhs), p.parse()?),
                _ => {
                    let rhs = Box::new(Self::parse_bp(p, r_bp)?);
                    let lhs = Box::new(lhs);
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

        loop {
            match peek_leaf(p) {
                Some(Token::MemberSep) => {
                    p.expect(Token::MemberSep)?;
                    let name_span = p.expect(Token::Ident)?;
                    let name = p.intern(name_span);

                    expr = if peek_paren(p) {
                        Self::Method(Box::new(expr), name, p.parse()?)
                    } else {
                        Self::Field(Box::new(expr), name)
                    };
                }

                Some(Token::BubbleUp) => {
                    let q = p.expect(Token::BubbleUp)?;
                    expr = Self::BubbleUp(Box::new(expr), q);
                }

                Some(Token::KwCatch) => {
                    p.expect(Token::KwCatch)?;
                    let pat: Pat = p.parse()?;
                    let block: StmtBlock = p.parse()?;
                    expr = Self::Catch {
                        expr: Box::new(expr),
                        pat,
                        block,
                    };
                }

                // Only treated as postfix when followed by `catch!`. A bare
                // `unsafe` here belongs to whatever comes after the expression.
                Some(Token::KwUnsafe) => {
                    let Ok(span) = p.try_do(|p| {
                        let start = p.expect(Token::KwUnsafe).ok_or(())?.start;
                        let end = p.expect(Token::KwCatchBang).ok_or(())?.end;
                        Ok::<_, ()>(start..end)
                    }) else {
                        break;
                    };
                    expr = Self::CatchUnsafe(Box::new(expr), span);
                }

                _ => break,
            }
        }

        Some(expr)
    }

    fn parse_primary(p: &mut Parser) -> Option<Self> {
        if peek_paren(p) {
            let (inner, span) = p.expect_delims(Delimiter::Paren, |p| {
                let e = Expr::parse(p)?;
                expect_end(p, "parenthesised expression")?;
                Some(e)
            })?;
            return Some(Self::Group(Box::new(inner?), span));
        }

        match peek_leaf(p) {
            Some(Token::KwNew) => return Self::parse_new(p),
            Some(Token::KwIf) => return Self::parse_if(p),
            _ => {}
        }

        if Path::speculate(p) {
            let path: Path = p.parse()?;
            return Some(if peek_paren(p) {
                Self::Function(path, p.parse()?)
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

        let access = p.try_do(|p| p.parse::<AccessLetMut>().ok_or(())).ok();

        let in_expr = if peek_paren(p) {
            let (inner, _) = p.expect_delims(Delimiter::Paren, |p| {
                p.expect(Token::KwIn)?;
                let e = Expr::parse(p)?;
                expect_end(p, "`in` expression")?;
                Some(e)
            })?;
            Some(Box::new(inner?))
        } else {
            None
        };

        // Parse only member access / calls here, so `new f()?` means `(new f())?`.
        let call = Self::parse_call_chain(p)?;
        if !matches!(call, Self::Function(..) | Self::Method(..)) {
            p.add_ouch(Error::ouch(
                "`new` must be followed by a function or method call",
                call.span(),
            ));
            return None;
        }

        Some(Self::NewExpr {
            span: start..call.span().end,
            access,
            in_expr,
            call: Box::new(call),
        })
    }

    /// Like `parse_postfix`, but only `.field` / `.method(args)`.
    fn parse_call_chain(p: &mut Parser) -> Option<Self> {
        let mut expr = Self::parse_primary(p)?;
        while p.eat(Token::MemberSep) {
            let name_span = p.expect(Token::Ident)?;
            let name = p.intern(name_span);
            expr = if peek_paren(p) {
                Self::Method(Box::new(expr), name, p.parse()?)
            } else {
                Self::Field(Box::new(expr), name)
            };
        }
        Some(expr)
    }

    /// `if cond { ... } [else { ... } | else if ...]`
    fn parse_if(p: &mut Parser) -> Option<Self> {
        let start = p.expect(Token::KwIf)?.start;

        let cond = Box::new(Expr::parse(p)?);
        let then_block: StmtBlock = p.parse()?;
        let mut end = then_block.span().end;

        let else_branch = if p.peek_token(Token::KwElse) {
            let else_token = p.expect(Token::KwElse)?;
            let branch = if peek_leaf(p) == Some(Token::KwIf) {
                ElseBranch::new_elif(else_token, Self::parse_if(p)?)
            } else {
                ElseBranch::new_else(else_token, p.parse()?)
            };
            end = branch.span().end;
            Some(Box::new(branch))
        } else {
            None
        };

        Some(Self::If {
            span: start..end,
            cond,
            then_block,
            else_branch,
        })
    }
}

impl Spanned for Expr {
    fn span(&self) -> Span {
        match self {
            Expr::Variable(p) => p.span(),
            Expr::Group(_, span) => span.clone(),
            Expr::Field(l, field) => l.span().start..field.span().end,
            Expr::Method(l, _, params) => l.span().start..params.span().end,
            Expr::Function(path, params) => path.span().start..params.span().end,
            Expr::BubbleUp(_, span) => span.clone(),
            Expr::Catch { expr, block, .. } => expr.span().start..block.span().end,
            Expr::CatchUnsafe(_, span) => span.clone(),
            Expr::NewExpr { span, .. } => span.clone(),
            Expr::As(l, t) => l.span().start..t.span().end,
            Expr::If { span, .. } => span.clone(),
            Expr::BoolAnd(l, r)
            | Expr::BoolOr(l, r)
            | Expr::MutAssign(l, r)
            | Expr::MetaAssign(l, r) => l.span().start..r.span().end,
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

#[derive(Debug)]
pub enum ElseBranch {
    If(Span, Box<Expr>),
    Block(Span, StmtBlock),
}

impl ElseBranch {
    pub fn new_elif(else_token: Span, if_expr: Expr) -> Self {
        Self::If(else_token.start..if_expr.span().end, Box::new(if_expr))
    }

    pub fn new_else(else_token: Span, else_block: StmtBlock) -> Self {
        Self::Block(else_token.start..else_block.span().end, else_block)
    }
}

impl Spanned for ElseBranch {
    fn span(&self) -> Span {
        match self {
            Self::If(span, _) | Self::Block(span, _) => span.clone(),
        }
    }
}
