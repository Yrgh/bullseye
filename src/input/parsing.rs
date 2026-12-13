use ustr::Ustr;

use crate::input::{
    Error, LineLocs, Sp, Span, Spanned,
    tokens::{Delimiter, Token, Tree},
};

pub trait Parse: Sized {
    fn parse(p: &mut Parser) -> Option<Self>;
}

pub trait Speculate {
    fn speculate(p: &Parser) -> bool;
}

pub struct Parser<'a> {
    trees: &'a [Tree],
    line_locs: &'a LineLocs<'a>,
    pos: usize,
    errors: Vec<Error>,
    next_span: Span,
    end_span: Span,
}

impl<'a> Parser<'a> {
    pub fn new(
        trees: &'a [Tree],
        line_locs: &'a LineLocs<'a>,
    ) -> Self {
        let end_span = Span::from(line_locs.src().len()..line_locs.src().len());
        
        Self {
            trees,
            line_locs,
            pos: 0,
            errors: Vec::new(),
            next_span: trees.first().map(|t| t.span()).unwrap_or(end_span),
            end_span,
        }
    }

    pub fn parse<T: Parse>(&mut self) -> Option<T> {
        T::parse(self)
    }

    pub fn parse_finish<T: Parse>(mut self) -> Result<T, Vec<Error>> {
        match T::parse(&mut self) {
            Some(_) if self.pos < self.trees.len() => {
                self.add_ouch(Error::ouch("excess tokens found", self.span()));
                Err(self.errors)
            }
            Some(val) if self.errors.is_empty() => Ok(val),
            _ => Err(self.errors),
        }
    }

    pub fn peek_tree(&self) -> Option<&Tree> {
        self.trees.get(self.pos)
    }

    pub fn peek_token(&self, tok: Token) -> bool {
        self.trees
            .get(self.pos)
            .is_some_and(|t| matches!(t, Tree::Leaf(tk, _) if tk == &tok))
    }

    pub fn expect(&mut self, ex_t: Token) -> Option<Span> {
        let Some(f_t) = self.trees.get(self.pos) else {
            self.add_ouch(Error::ouch(
                format!("unexpected delimiter close (expected {:?})", ex_t),
                self.next_span,
            ));
            return None;
        };

        let (f_t, span) = match f_t {
            Tree::Group(_, _, _) => {
                self.add_ouch(Error::ouch(
                    format!("unexpected delimiter open (expected {:?})", ex_t),
                    self.next_span,
                ));
                return None;
            }
            Tree::Leaf(f_t, span) => (*f_t, span),
        };

        if f_t != ex_t {
            self.add_ouch(Error::ouch(
                format!("unexpected token (expected {:?})", ex_t),
                self.next_span,
            ));
            return None;
        }

        self.pos += 1;
        self.evaluate_next_span();

        Some(*span)
    }

    pub fn expect_delims<T>(
        &mut self,
        ex_d: Delimiter,
        f: impl FnOnce(&mut Parser<'_>) -> T,
    ) -> Option<(T, Span)> {
        let Some(f_t) = self.trees.get(self.pos) else {
            self.add_ouch(Error::ouch(
                format!("unexpected delimiter close (expected {:?})", ex_d),
                self.next_span,
            ));
            return None;
        };

        let (f_d, children, full_span) = match f_t {
            Tree::Leaf(_, _) => {
                self.add_ouch(Error::ouch(
                    format!("unexpected token (expected {:?})", ex_d),
                    self.next_span,
                ));
                return None;
            }
            Tree::Group(f_d, children, span) => (*f_d, children, span),
        };

        if f_d != ex_d {
            self.add_ouch(Error::ouch(
                format!("incorrect delimiter (expected {:?})", ex_d),
                self.next_span,
            ));
            return None;
        }

        let trees = &self.trees[self.pos + 1..self.pos + 1 + *children as usize];

        let mut p = Parser {
            trees,
            line_locs: self.line_locs,
            pos: 0,
            next_span: trees
                .first()
                .map(|t| t.span())
                .unwrap_or(Span::new(full_span.start + 1, full_span.end)),
            end_span: Span::new(full_span.end - 1, full_span.end),
            errors: Vec::new(),
        };

        let v = f(&mut p);

        self.errors.extend(p.errors);

        self.pos += 1 + *children as usize;
        self.evaluate_next_span();

        Some((v, *full_span))
    }

    /// Consumes a token if it is correct, discarding the span, and doing
    /// nothing if the token is not correct.
    pub fn eat(&mut self, tok: Token) -> bool {
        if self.peek_token(tok) {
            self.expect(tok);
            true
        } else {
            false
        }
    }

    /// Skips ahead until it eats `token` or reaches the end
    pub fn next_checkpoint(&mut self, token: Token) {
        while let Some(tree) = self.peek_tree() {
            match tree {
                Tree::Leaf(tk, _) if tk == &token => break,
                Tree::Group(_, skip, _) => self.pos += *skip as usize + 1,
                Tree::Leaf(_, _) => break,
            }
        }

        self.evaluate_next_span();
    }

    /// Parses until the delimiters end, requiring a comma between each.
    ///
    /// If an error occurs, it returns any successfully-parsed values.
    pub fn comma_separated<T: Parse>(&mut self) -> Vec<T> {
        let mut out = Vec::new();
        while self.pos < self.trees.len() {
            if !out.is_empty() {
                let Some(_) = self.expect(Token::Comma) else {
                    return out;
                };
            }

            let Some(v) = self.parse() else {
                return out;
            };

            out.push(v);
        }
        out
    }

    pub fn repeat<T: Parse>(&mut self) -> Vec<T> {
        let mut out = Vec::new();
        while self.pos < self.trees.len() {
            let Some(v) = self.parse() else {
                return out;
            };

            out.push(v);
        }
        out
    }

    fn evaluate_next_span(&mut self) {
        if let Some(tree) = self.trees.get(self.pos) {
            self.next_span = tree.span();
        } else {
            self.next_span = self.end_span;
        }
    }

    pub fn line_locs(&self) -> &LineLocs<'_> {
        self.line_locs
    }

    pub fn intern(&self, span: Span) -> Sp<Ustr> {
        Sp::new(Ustr::from(&self.line_locs.src()[span.as_usize()]), span)
    }

    pub fn span(&self) -> Span {
        self.next_span
    }

    #[track_caller]
    pub fn add_ouch(&mut self, error: Result<!, Error>) {
        let Err(error) = error;
        // panic!();
        self.errors.push(error);
    }

    /// Forks the parser and runs a closure.
    pub fn try_do<T, E>(
        &mut self,
        f: impl FnOnce(&mut Parser<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut fork = Parser {
            trees: self.trees,
            line_locs: self.line_locs,
            pos: self.pos,
            errors: Vec::new(),
            next_span: self.next_span,
            end_span: self.end_span,
        };

        let result = f(&mut fork);

        if result.is_ok() {
            self.pos = fork.pos;
            self.errors.extend(fork.errors);
            self.next_span = fork.next_span;
        }

        result
    }
}

pub fn peek_leaf(p: &Parser) -> Option<Token> {
    match p.peek_tree()? {
        Tree::Leaf(t, _) => Some(*t),
        Tree::Group(..) => None,
    }
}

pub fn peek_paren(p: &Parser) -> bool {
    matches!(p.peek_tree(), Some(Tree::Group(Delimiter::Paren, _, _)))
}

/// Errors if the (inner) parser still has trees left.
pub fn expect_end(p: &mut Parser, what: &str) -> Option<()> {
    if p.peek_tree().is_some() {
        p.add_ouch(Error::ouch(
            format!("unexpected token after {what}"),
            p.span(),
        ));
        return None;
    }
    Some(())
}
