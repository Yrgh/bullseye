use crate::input::parsing::{Parse, Parser};

#[derive(Debug)]
pub enum Pat {
    
}

impl Parse for Pat {
    fn parse(p: &mut Parser) -> Option<Self> {
        Some(todo!())
    }
}