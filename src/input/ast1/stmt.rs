use crate::input::{
    Span, Spanned,
    ast1::expr::Expr,
    parsing::{Parse, Parser, Speculate, peek_leaf},
    pretty::{Pretty, Printer},
    tokens::{Delimiter, Token, Tree},
};

#[derive(Debug)]
pub struct StmtBlock {
    pub span: Span,
    // (stmt, end_with_semi)
    pub stmts: Vec<(Stmt, bool)>,
}

impl StmtBlock {
    fn parse_internal(p: &mut Parser) -> Vec<(Stmt, bool)> {
        let mut stmts = Vec::new();

        while p.peek_tree().is_some() {
            let stmt = p.parse();

            let Some(stmt) = stmt else {
                p.next_checkpoint(Token::Semi);
                continue;
            };

            stmts.push((stmt, p.eat(Token::Semi)));
        }

        stmts
    }
}

impl Spanned for StmtBlock {
    fn span(&self) -> Span {
        self.span
    }
}

impl Parse for StmtBlock {
    fn parse(p: &mut Parser) -> Option<Self> {
        let (stmts, span) = p.expect_delims(Delimiter::Curly, Self::parse_internal)?;

        Some(Self { span, stmts })
    }
}

impl Speculate for StmtBlock {
    fn speculate(p: &Parser) -> bool {
        matches!(p.peek_tree(), Some(Tree::Group(Delimiter::Curly, _, _)))
    }
}

impl Pretty for StmtBlock {
    fn fmt_pretty(&self, p: &mut Printer) {
        p.text("{");
        p.scoped(|p2| {
            let mut needs_nl = false;
            for (stmt, has_semi) in &self.stmts {
                if needs_nl {
                    p2.newline();
                } else {
                    needs_nl = true;
                }

                stmt.fmt_pretty(p2);
                if *has_semi {
                    p2.text(";");
                }
            }
        });
        p.text("}");
    }
}

#[derive(Debug)]
pub enum Stmt {
    Expr(Expr),
    Return(Span, Option<Expr>),
    Yield(Span, Option<Expr>),
}

impl Spanned for Stmt {
    fn span(&self) -> Span {
        match self {
            Self::Expr(e) => e.span(),
            Self::Return(span, _) | Self::Yield(span, _) => *span,
        }
    }
}

impl Parse for Stmt {
    fn parse(p: &mut Parser) -> Option<Self> {
        if p.peek_token(Token::KwReturn) {
            let mut span = p.expect(Token::KwReturn)?;

            let expr = if p.peek_token(Token::Semi) {
                None
            } else {
                let expr: Expr = p.parse()?;
                span.end = expr.span().end;
                Some(expr)
            };

            return Some(Self::Return(span, expr));
        }

        if p.peek_token(Token::KwYield) {
            let mut span = p.expect(Token::KwYield)?;

            // End-of-statement
            let expr = if matches!(peek_leaf(p), Some(Token::Semi) | None) {
                None
            } else {
                let expr: Expr = p.parse()?;
                span.end = expr.span().end;
                Some(expr)
            };

            return Some(Self::Yield(span, expr));
        }

        Some(Self::Expr(p.parse()?))
    }
}

impl Pretty for Stmt {
    fn fmt_pretty(&self, p: &mut Printer) {
        match self {
            Self::Expr(e) => e.fmt_pretty(p),
            Self::Return(_, e) => {
                p.text("return");
                if let Some(e) = e {
                    p.text(" ");
                    e.fmt_pretty(p);
                }
            }
            Self::Yield(_, e) => {
                p.text("yield");
                if let Some(e) = e {
                    p.text(" ");
                    e.fmt_pretty(p);
                }
            }
        }
    }
}
