use ustr::Ustr;

use crate::input::{
    Error, Sp, Span, Spanned, ast1::{
        expr::Expr, item::GenericName, stmt::StmtBlock, type_::{AccessLetMut, AccessMode, ThrowType, Type},
    }, parsing::{Parse, Parser, Speculate}, pretty::{Pretty, Printer}, tokens::{Delimiter, Token},
};

#[derive(Debug)]
pub struct FnParams {
    pub span: Span,
    pub params: Vec<Expr>,
}

impl Spanned for FnParams {
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for FnParams {
    fn parse(p: &mut Parser) -> Option<Self> {
        let (args, span) = p.expect_delims(Delimiter::Paren, |p| p.comma_separated())?;
        Some(Self { span, params: args })
    }
}

impl Pretty for FnParams {
    fn fmt_pretty(&self, p: &mut Printer) {
        p.text("(");
        p.scoped(|p2| {
            let mut needs_nl = false;

            for param in &self.params {
                if needs_nl {
                    p2.text(",");
                    p2.newline();
                } else {
                    needs_nl = true;
                }

                param.fmt_pretty(p2);
            }
        });
        p.text(")");
    }
}

#[derive(Debug)]
pub struct Context {
    pub span: Span,
    pub elems: Vec<ContextElem>,
}

impl Spanned for Context {
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for Context {
    fn parse(p: &mut Parser) -> Option<Self> {
        let kw_span = p.expect(Token::KwCtx)?;
        let (elems, dspan) = p.expect_delims(Delimiter::Paren, |p2| p2.comma_separated())?;
        Some(Self {
            span: Span::new(kw_span.start, dspan.end),
            elems,
        })
    }
}

impl Speculate for Context {
    fn speculate(p: &Parser) -> bool {
        p.peek_token(Token::KwCtx)
    }
}

#[derive(Debug)]
// ..E or let/mut x: Type
pub enum ContextElem {
    Var {
        acc: AccessLetMut,
        name: Sp<Ustr>,
        ty: Type,
    },
    Spread(Span, Sp<Ustr>),
}

impl Spanned for ContextElem {
    fn span(&self) -> Span {
        match self {
            Self::Var { acc, ty, .. } => Span::new(acc.span().start, ty.span().end),
            Self::Spread(s, _) => *s,
        }
    }
}

impl Parse for ContextElem {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::RangeExcl) {
            let dots = p.expect(Token::RangeExcl)?;
            let name_span = p.expect(Token::Ident)?;
            let name = p.intern(name_span);
            Some(Self::Spread(Span::new(dots.start, name_span.end), name))
        } else {
            let acc = p.parse()?;
            let name_span = p.expect(Token::Ident)?;
            let name = p.intern(name_span);
            p.expect(Token::Colon)?;
            let ty = p.parse()?;
            Some(Self::Var { acc, name, ty })
        }
    }
}

pub struct Signature {
    // Does NOT include the fn keyword
    pub span: Span,
    pub name: GenericName,

    pub args: Vec<FnArg>,
    pub ctx: Option<Context>,

    // Whether we are doing return (false) or return new (true)
    pub ret_new: bool,
    pub ret_am: AccessMode,
    pub ret_ty: Type,
    // No return specified = return null
    pub throws: Option<ThrowType>,
}

impl Spanned for Signature {
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for Signature {
    fn parse(p: &mut Parser) -> Option<Self> {
        let name: GenericName = p.parse()?;
        let (args, dspan) = p.expect_delims(Delimiter::Paren, |p2| p2.comma_separated())?;

        let mut end = dspan.end;

        let ctx = if Context::speculate(p) {
            let ctx: Context = p.parse()?;
            end = ctx.span().end;
            Some(ctx)
        } else {
            None
        };

        let (ret_new, ret_am, ret_ty) = if p.eat(Token::KwReturn) {
            let ret_new = p.eat(Token::KwNew);
            let ret_am = p.parse()?;
            let ret_ty: Type = p.parse()?;
            end = ret_ty.span().end;
            (ret_new, ret_am, ret_ty)
        } else {
            (
                false,
                AccessMode::Own(Span::new(0, 0)),
                Type::Null(Span::new(0, 0)),
            )
        };

        let throws = if p.peek_token(Token::KwThrow) {
            let throw: ThrowType = p.parse()?;
            end = throw.span().end;
            Some(throw)
        } else {
            None
        };

        Some(Self {
            span: Span::new(name.span().start, end),
            name,
            args,
            ctx,
            ret_new,
            ret_am,
            ret_ty,
            throws,
        })
    }
}

pub struct FunctionDef {
    pub span: Span,
    pub sig: Signature,
    pub block: StmtBlock
}

impl Parse for FunctionDef {
    fn parse(p: &mut Parser) -> Option<Self> {
        let start = p.expect(Token::KwFn)?.start;
        let sig: Signature = p.parse()?;
        let block: StmtBlock = p.parse()?;

        Some(Self {
            span: Span::new(start, block.span().end),
            sig,
            block,
        })
    }
}

impl Speculate for FunctionDef {
    fn speculate(p: &Parser) -> bool {
        p.peek_token(Token::KwFn)
    }
}

pub struct FnArg {
    pub access: AccessOrNew,
    pub name: ArgName,
    pub type_: Type,
}

impl Parse for FnArg {
    fn parse(p: &mut Parser) -> Option<Self> {
        let access = p.parse()?;
        let name = p.parse()?;
        let type_ = p.parse()?;
        Some(Self {
            access,
            name,
            type_,
        })
    }
}

pub enum AccessOrNew {
    Access(AccessMode),
    New(Span),
}

impl Parse for AccessOrNew {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::KwNew) {
            Some(Self::New(p.expect(Token::KwNew)?))
        } else {
            Some(Self::Access(p.parse()?))
        }
    }
}

pub enum ArgName {
    Self_(Span),
    Ident(Sp<Ustr>),
}

impl Parse for ArgName {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::KwSelf) {
            Some(Self::Self_(p.expect(Token::KwSelf)?))
        } else if p.peek_token(Token::Ident) {
            let span = p.expect(Token::Ident)?;
            Some(Self::Ident(p.intern(span)))
        } else {
            p.add_ouch(Error::ouch(
                "expected `self`, `ctx`, or an identified",
                p.span(),
            ));
            None
        }
    }
}
