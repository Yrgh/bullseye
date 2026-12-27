use ustr::Ustr;

use crate::input::{
    Error, Sp, Span, Spanned,
    parsing::{Parse, Parser, Speculate},
    pretty::{Pretty, Printer},
    tokens::{Delimiter, Token, Tree},
};

#[derive(Debug)]
pub struct Path {
    pub span: Span,
    pub is_root: bool, // pkg:: or not
    pub parts: Vec<PathPart>,
}

impl Path {
    pub fn from_ident(ident: Sp<Ustr>) -> Self {
        Self {
            span: ident.span(),
            is_root: false,
            parts: vec![PathPart::from_ident(ident)],
        }
    }

    pub fn from_idents(idents: impl IntoIterator<Item = Sp<Ustr>>) -> Self {
        let parts: Vec<_> = idents.into_iter().map(PathPart::from_ident).collect();
        assert!(!parts.is_empty());
        Self {
            span: Span::new(parts[0].span().start, parts[parts.len() - 1].span().end),
            is_root: false,
            parts,
        }
    }

    pub fn as_ident(&self) -> Option<Sp<Ustr>> {
        if self.parts.len() == 1
            && let PathPart::Normal(Sp { node, span }) = &self.parts[0]
        {
            return Some(Sp::new(node.ident, *span));
        }

        None
    }
}

impl Parse for Path {
    fn parse(p: &mut Parser) -> Option<Self> {
        let (is_root, mut out_span) = if p.peek_token(Token::KwPkg) {
            (true, p.expect(Token::KwPkg))
        } else {
            (false, None)
        };

        let mut parts = Vec::new();

        loop {
            if (!parts.is_empty() || is_root) && !p.eat(Token::PathSep) {
                break;
            }

            let part: PathPart = p.parse()?;
            let in_span = part.span();
            parts.push(part);

            out_span = if let Some(out_span) = out_span {
                Some((out_span.start..in_span.end).into())
            } else {
                Some(in_span)
            };
        }

        if !is_root && parts.is_empty() {
            p.add_ouch(Error::ouch(
                "expected identifier or `pkg` in path",
                p.span(),
            ));
            return None;
        }

        Some(Self {
            is_root,
            parts,
            span: out_span?,
        })
    }
}

impl Speculate for Path {
    fn speculate(p: &Parser) -> bool {
        matches!(
            p.peek_tree(),
            Some(Tree::Leaf(Token::KwPkg | Token::Ident, _) | Tree::Group(Delimiter::Square, _, _))
        )
    }
}

impl Spanned for Path {
    fn span(&self) -> Span {
        self.span
    }
}

impl Pretty for Path {
    fn fmt_pretty(&self, p: &mut Printer) {
        if self.is_root {
            p.text("pkg::");
        }

        let mut needs_sep = false;

        for part in &self.parts {
            if needs_sep {
                p.text("::");
            } else {
                needs_sep = true;
            }

            part.fmt_pretty(p);
        }
    }
}

#[derive(Debug)]
pub enum PathPart {
    Normal(Sp<MaybeGen>),
    ExtQualified {
        span: Span,
        primary: MaybeGen,
        ext: Box<Path>,
    },
}

impl PathPart {
    pub fn from_ident(ident: Sp<Ustr>) -> Self {
        let Sp { node, span } = ident;
        Self::Normal(Sp::new(
            MaybeGen {
                ident: node,
                gen_params: None,
            },
            span,
        ))
    }
}

impl Spanned for PathPart {
    fn span(&self) -> Span {
        match self {
            Self::Normal(sp) => sp.span(),
            Self::ExtQualified { span, .. } => *span,
        }
    }
}

impl Parse for PathPart {
    fn parse(p: &mut Parser) -> Option<Self> {
        if matches!(p.peek_tree(), Some(Tree::Group(Delimiter::Square, _, _))) {
            let (inside, span) = p.expect_delims(Delimiter::Square, |p2| {
                let mg: MaybeGen = p2.parse()?;
                p2.expect(Token::KwAs)?;
                let ext: Path = p2.parse()?;
                Some((mg, Box::new(ext)))
            })?;
            let (primary, ext) = inside?;
            return Some(PathPart::ExtQualified { span, primary, ext });
        }

        // Ugly but it works-ish
        let start = p.span().start;
        let mg = p.parse()?;
        let span = Span::new(start, p.span().start);

        Some(Self::Normal(Sp::new(mg, span)))
    }
}

impl Pretty for PathPart {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Normal(Sp {
                node:
                    MaybeGen {
                        ident,
                        gen_params: Some(_gp),
                    },
                ..
            }) => {
                p.text(ident);
            }
            Self::Normal(Sp {
                node:
                    MaybeGen {
                        ident,
                        gen_params: None,
                    },
                ..
            }) => {
                p.text(ident);
            }
            Self::ExtQualified {
                primary:
                    MaybeGen {
                        ident,
                        gen_params: Some(_gp),
                    },
                ext,
                ..
            } => {
                p.text("[");
                p.scoped(|p2| {
                    p2.text(ident);
                    p2.text(" as ");
                    ext.fmt_pretty(p2);
                });
                p.text("]");
            }
            Self::ExtQualified {
                primary:
                    MaybeGen {
                        ident,
                        gen_params: None,
                    },
                ext,
                ..
            } => {
                p.text("[");
                p.scoped(|p2| {
                    p2.text(ident);
                    p2.text(" as ");
                    ext.fmt_pretty(p2);
                });
                p.text("]");
            }
        }
    }
}

#[derive(Debug)]
pub struct MaybeGen {
    pub ident: Ustr, // TODO: Allow any ident-like token (e.g drop, self, Implr, etc)
    pub gen_params: Option<GenParams>,
}

impl Parse for MaybeGen {
    fn parse(p: &mut Parser) -> Option<Self> {
        let ident_span = p.expect(Token::Ident)?;
        let ident = p.intern(ident_span).node();
        let gen_params = if GenParams::speculate(p) {
            Some(p.parse()?)
        } else {
            None
        };
        Some(Self { ident, gen_params })
    }
}

#[derive(Debug)]
pub struct GenParams {}

impl Speculate for GenParams {
    fn speculate(p: &Parser) -> bool {
        matches!(p.peek_tree(), Some(Tree::Group(Delimiter::Square, _, _)))
    }
}

impl Parse for GenParams {
    fn parse(p: &mut Parser) -> Option<Self> {
        p.expect_delims(Delimiter::Square, |_| {})?;
        Some(Self {})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{LineLocs, parse_str, tokens::lex};

    macro_rules! path_snap {
        ($($name:ident: $src:expr,)*) => {$(
            #[test]
            fn $name() {
                insta::assert_debug_snapshot!(parse_str::<Path>($src));
            }
        )*};
    }

    path_snap! {
        single: "foo",
        multi: "foo::bar::baz",
        rooted: "pkg::foo::bar",
        bare_pkg: "pkg",
        trailing_sep: "foo::",
        leading_sep: "::foo",
        keyword_part: "foo::fn",
        empty: "",
        number_start: "1::a",
        group_start: "(foo)",
    }

    #[test]
    fn speculate() {
        let results: Vec<_> = ["foo", "pkg::a", "::a", "1", "(a)", ""]
            .into_iter()
            .map(|src| {
                let ll = LineLocs::new(src);
                let (trees, _) = lex(src);
                (
                    src,
                    Path::speculate(&Parser::new(&trees, &ll, &mut Default::default())),
                )
            })
            .collect();
        insta::assert_debug_snapshot!(results);
    }
}
