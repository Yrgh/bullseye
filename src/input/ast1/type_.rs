use ustr::Ustr;

use crate::input::{
    Error, Sp, Span, Spanned,
    ast1::path::Path,
    parsing::{Parse, Parser, Speculate, peek_leaf},
    pretty::{Pretty, Printer},
    tokens::{Delimiter, Token},
};

#[derive(Debug)]
pub enum Type {
    Path(Path),
    Throw(ThrowType),
    Null(Span),
    UnsafeMut(Span, Box<Type>),
    MaybeUninit(Span, Box<Type>), // unsafe null? X
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self {
            Self::Path(p) => p.span(),
            Self::Throw(t) => t.span(),
            Self::Null(s) | Self::UnsafeMut(s, _) | Self::MaybeUninit(s, _) => *s,
        }
    }
}

impl Parse for Type {
    fn parse(p: &mut Parser) -> Option<Self> {
        if Path::speculate(p) {
            return Some(Self::Path(p.parse()?));
        }

        p.add_ouch(Error::ouch("no ", p.span()));
        None
    }
}

impl Pretty for Type {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Path(path) => path.fmt_pretty(p),
            Self::Throw(t) => t.fmt_pretty(p),
            Self::Null(_) => p.text("null"),
            Self::UnsafeMut(_, t) => {
                p.text("unsafe mut");
                p.scoped(|p2| t.fmt_pretty(p2));
            }
            Self::MaybeUninit(_, t) => {
                p.text("unsafe null?");
                p.scoped(|p2| t.fmt_pretty(p2));
            }
        }
    }
}

#[derive(Debug)]
pub enum AccessMode {
    Let(Span),
    Mut(Span),
    Own(Span),
    Gen(Sp<Ustr>),
}

impl Speculate for AccessMode {
    fn speculate(p: &Parser) -> bool {
        matches!(
            peek_leaf(p),
            Some(Token::KwLet | Token::KwMut | Token::KwOwn | Token::GenAccess)
        )
    }
}

impl Spanned for AccessMode {
    fn span(&self) -> Span {
        match self {
            Self::Let(span) | Self::Mut(span) | Self::Own(span) => *span,
            Self::Gen(sp) => sp.span(),
        }
    }
}

impl Parse for AccessMode {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::KwLet) {
            Some(Self::Let(p.expect(Token::KwLet)?))
        } else if p.peek_token(Token::KwMut) {
            Some(Self::Mut(p.expect(Token::KwMut)?))
        } else if p.peek_token(Token::KwOwn) {
            Some(Self::Own(p.expect(Token::KwOwn)?))
        } else if p.peek_token(Token::GenAccess) {
            let span = p.expect(Token::GenAccess)?;
            Some(Self::Gen(p.intern(span)))
        } else {
            p.add_ouch(Error::ouch(
                "expected `let`, `mut`, `own`, or a `#name` access mode",
                p.span(),
            ));
            None
        }
    }
}

impl Pretty for AccessMode {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Let(_) => p.text("let"),
            Self::Mut(_) => p.text("mut"),
            Self::Own(_) => p.text("own"),
            Self::Gen(g) => p.slice(g),
        }
    }
}

#[derive(Debug)]
pub enum AccessLetMut {
    Let(Span),
    Mut(Span),
}

impl Speculate for AccessLetMut {
    fn speculate(p: &Parser) -> bool {
        matches!(peek_leaf(p), Some(Token::KwLet | Token::KwMut))
    }
}

impl Spanned for AccessLetMut {
    fn span(&self) -> Span {
        match self {
            Self::Let(span) | Self::Mut(span) => *span,
        }
    }
}

impl Parse for AccessLetMut {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::KwLet) {
            Some(Self::Let(p.expect(Token::KwLet)?))
        } else if p.peek_token(Token::KwMut) {
            Some(Self::Mut(p.expect(Token::KwMut)?))
        } else {
            p.add_ouch(Error::ouch("expected `let` or `mut`", p.span()));
            None
        }
    }
}

impl Pretty for AccessLetMut {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Let(_) => p.text("let"),
            Self::Mut(_) => p.text("mut"),
        }
    }
}

#[derive(Debug)]
pub struct ThrowType {
    pub span: Span,
    pub elems: Vec<ThrowTypeElem>,
}

impl Spanned for ThrowType {
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for ThrowType {
    fn parse(p: &mut Parser) -> Option<Self> {
        let kw_span = p.expect(Token::KwThrow)?;
        let (elems, dspan) = p.expect_delims(Delimiter::Angle, |p2| p2.comma_separated())?;
        Some(Self {
            span: Span::new(kw_span.start, dspan.end),
            elems,
        })
    }
}

impl Speculate for ThrowType {
    fn speculate(p: &Parser) -> bool {
        p.peek_token(Token::KwThrow)
    }
}

impl Pretty for ThrowType {
    fn fmt_pretty(&self, p: &mut Printer) {
        p.text("throw<");
        p.scoped(|p2| {
            for elem in &self.elems {
                match elem {
                    ThrowTypeElem::Spread(s, _) => p2.slice(s),
                    ThrowTypeElem::Type(t) => t.fmt_pretty(p2),
                }
                p2.text(",");
                p2.newline();
            }
        });
        p.text(">");
    }
}

#[derive(Debug)]
// ..E or Type
pub enum ThrowTypeElem {
    Type(Type),
    Spread(Span, Sp<Ustr>),
}

impl Spanned for ThrowTypeElem {
    fn span(&self) -> Span {
        match self {
            Self::Type(t) => t.span(),
            Self::Spread(s, _) => *s,
        }
    }
}

impl Parse for ThrowTypeElem {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::RangeExcl) {
            let dots = p.expect(Token::RangeExcl)?;
            let name_span = p.expect(Token::Ident)?;
            let name = p.intern(name_span);
            Some(Self::Spread(Span::new(dots.start, name_span.end), name))
        } else {
            Some(Self::Type(p.parse()?))
        }
    }
}
