use ustr::Ustr;

use crate::input::{Sp, Span, Spanned, parsing::{Parse, Parser}, tokens::{Delimiter, Token, Tree}};

pub struct GenericName {
    pub span: Span,
    pub name: Sp<Ustr>,
    pub args: Vec<GenericArgument>,
}

impl Spanned for GenericName{
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for GenericName {
    fn parse(p: &mut Parser) -> Option<Self> {
        let name_span = p.expect(Token::Ident)?;
        let name = p.intern(name_span);

        if matches!(p.peek_tree(), Some(Tree::Group(Delimiter::Square, _, _))) {
            let (args, delim_span) = p.expect_delims(Delimiter::Square, |p2| {
                p2.comma_separated()
            })?;

            Some(Self { span: Span::new(name_span.start, delim_span.end), name, args })
        } else {
            Some(Self { span: name_span, name, args: vec![] })
        }
    }
}

pub enum GenericArgument {
    
}

impl Parse for GenericArgument {
    fn parse(_p: &mut Parser) -> Option<Self> {
        None
    }
}