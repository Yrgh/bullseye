use ustr::Ustr;

use crate::input::{
    Error, Sp, Span, Spanned,
    ast1::{
        expr::Expr,
        item::GenericName,
        stmt::StmtBlock,
        type_::{AccessMode, Type},
    },
    parsing::{Parse, Parser, Speculate, peek_leaf},
    pretty::{Pretty, Printer},
    tokens::{Delimiter, Token},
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

pub struct Signature {
    pub args: Vec<FnArg>,
    pub ret: Option<(ReturnForm, Type)>,
}

pub struct NormalFunctionDef {
    pub span: Span,
    pub name: GenericName,
    pub args: Vec<FnArg>,
    pub ret: Option<(ReturnForm, Type)>,
    // pub throws: Option<ThrowType>,
    pub code: Option<StmtBlock>,
}

impl Parse for NormalFunctionDef {
    fn parse(p: &mut Parser) -> Option<Self> {
        let fn_span = p.expect(Token::KwFn)?;
        let name: GenericName = p.parse()?;

        let (args, args_span) = p.expect_delims(Delimiter::Paren, |p2| p2.comma_separated())?;
        let mut span_end = args_span.end;

        let ret = if ReturnForm::speculate(p) {
            let rf: ReturnForm = p.parse()?;
            let ty: Type = p.parse()?;
            span_end = ty.span().end;
            Some((rf, ty))
        } else {
            p.expect(Token::Semi)?;
            None
        };

        let code = if StmtBlock::speculate(p) {
            let block: StmtBlock = p.parse()?;
            span_end = block.span().end;
            Some(block)
        } else {
            None
        };

        Some(Self {
            span: Span::new(fn_span.start, span_end),
            name,
            args,
            ret,
            code,
        })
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
    Ctx(Span),
    Ident(Sp<Ustr>),
}

impl Parse for ArgName {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::KwSelf) {
            Some(Self::Self_(p.expect(Token::KwSelf)?))
        } else if p.peek_token(Token::KwCtx) {
            Some(Self::Ctx(p.expect(Token::KwCtx)?))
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

pub enum ReturnForm {
    ReturnNew,
    ReturnOwn,
    YieldNew(AccessMode),
    YieldOther(AccessMode),
}

impl Parse for ReturnForm {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.eat(Token::KwYield) {
            if p.eat(Token::KwNew) {
                Some(Self::YieldNew(p.parse()?))
            } else {
                Some(Self::YieldOther(p.parse()?))
            }
        } else if p.eat(Token::KwReturn) {
            if p.eat(Token::KwNew) {
                Some(Self::ReturnNew)
            } else {
                Some(Self::ReturnOwn)
            }
        } else {
            p.add_ouch(Error::ouch("expected `yield` or `return`", p.span()));
            None
        }
    }
}

impl Speculate for ReturnForm {
    fn speculate(p: &Parser) -> bool {
        matches!(peek_leaf(p), Some(Token::KwReturn | Token::KwYield))
    }
}

pub struct DropDef {
    pub span: Span,
    pub is_enabled: bool,
}
