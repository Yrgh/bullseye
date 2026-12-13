use ustr::Ustr;

use crate::input::{
    Error, Sp, Span, Spanned,
    ast1::path::Path,
    parsing::{Parse, Parser, Speculate, peek_leaf},
    pretty::{Pretty, Printer},
    tokens::Token,
};

#[derive(Debug)]
pub enum Type {
    Path(Path),
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self {
            Self::Path(p) => p.span(),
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
