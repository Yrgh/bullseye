use crate::input::{
    ast1::type_::Type,
    parsing::{Parse, Parser},
    pretty::{Pretty, Printer},
};

#[derive(Debug)]
pub enum Pat {
    Type(Type),
}

impl Parse for Pat {
    fn parse(p: &mut Parser) -> Option<Self> {
        Some(Self::Type(p.parse()?))
    }
}

impl Pretty for Pat {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Type(t) => t.fmt_pretty(p),
        }
    }
}
