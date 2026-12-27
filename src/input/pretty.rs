use crate::input::{Spanned, ast1::expr::ExprArena};

pub trait Pretty {
    fn fmt_pretty(&self, p: &mut Printer);
}

pub struct Printer<'a> {
    src: &'a str,
    out: String,
    depth: usize,
    expr_arena: &'a ExprArena,
}

impl<'a> Printer<'a> {
    pub fn new(src: &'a str, expr_arena: &'a ExprArena) -> Self {
        Self {
            src,
            out: String::new(),
            depth: 0,
            expr_arena,
        }
    }

    pub fn finish(self) -> String {
        self.out
    }

    pub fn pretty(src: &'a str, expr_arena: &'a ExprArena, i: &impl Pretty) -> String {
        let mut p = Self::new(src, expr_arena);
        i.fmt_pretty(&mut p);
        p.finish()
    }

    pub fn text(&mut self, s: &str) {
        self.out.push_str(s);
    }

    pub fn slice(&mut self, s: &impl Spanned) {
        self.text(self.src[s.span().as_usize()].trim());
    }

    pub fn newline(&mut self) {
        self.out.push('\n');

        self.out.reserve(self.depth * 4);
        for _ in 0..self.depth {
            self.out.push_str("    ");
        }
    }

    pub fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        self.depth += 1;
        self.newline();
        f(self);
        self.depth -= 1;
        self.newline();
    }

    pub fn expr_arena(&self) -> &'a ExprArena {
        self.expr_arena
    }
}
