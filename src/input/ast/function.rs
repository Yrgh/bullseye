use logos::Span;

use crate::input::{
    Spanned,
    ast::expr::Expr,
    parsing::{Parse, Parser},
    tokens::Delimiter,
};

#[derive(Debug)]
pub struct FnParams {
    pub span: Span,
    pub args: Vec<Expr>,
}

impl Spanned for FnParams {
    fn span(&self) -> Span {
        self.span.clone()
    }
}

impl Parse for FnParams {
    fn parse(p: &mut Parser) -> Option<Self> {
        let (args, span) = p.expect_delims(Delimiter::Paren, |p| p.comma_separated())?;
        Some(Self { span, args })
    }
}
