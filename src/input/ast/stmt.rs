use crate::input::{Spanned, parsing::{Parse, Parser}};

#[derive(Debug)]
pub struct StmtBlock {
    
}

impl Spanned for StmtBlock {
    fn span(&self) -> logos::Span {
        todo!()
    }
}

impl Parse for StmtBlock {
    fn parse(p: &mut Parser) -> Option<Self> {
        Some(Self {})
    }
}