use logos::Span;
use ustr::Ustr;

use crate::input::{
    Error, Sp, Spanned, parsing::{Parse, Parser, Speculate,}, tokens::{Token, Tree},
};

#[derive(Debug)]
pub struct Path {
    pub span: Span,
    pub is_root: bool, // pkg:: or not
    pub parts: Vec<Sp<Ustr>>,
    // pub generics: GenericParams,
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

            let in_span = p.expect(Token::Ident)?;
            parts.push(p.intern(in_span.clone()));

            out_span = if let Some(out_span) = out_span {
                Some(out_span.start..in_span.end)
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
            Some(Tree::Leaf(Token::KwPkg | Token::Ident, _))
        )
    }
}

impl Spanned for Path { 
    fn span(&self) -> Span {
        self.span.clone()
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
                let trees = lex(src).unwrap();
                let end = src.len()..src.len();
                let p = Parser::new(&trees, &ll, end.clone(), end);
                (src, Path::speculate(&p))
            })
            .collect();
        insta::assert_debug_snapshot!(results);
    }
}