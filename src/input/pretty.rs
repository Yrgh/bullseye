use crate::input::Spanned;

pub trait Pretty {
    fn fmt_pretty(&self, p: &mut Printer);
}

pub struct Printer<'a> {
    src: &'a str,
    out: String,
    depth: usize,
}

impl<'a> Printer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            out: String::new(),
            depth: 0,
        }
    }

    pub fn finish(self) -> String {
        self.out
    }

    pub fn pretty(src: &'a str, i: &impl Pretty) -> String {
        let mut p = Self::new(src);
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
}
