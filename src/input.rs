//! Retrieving tokens from source material

use ustr::Ustr;

#[cfg(test)]
use crate::input::{
    parsing::{Parse, Parser},
    tokens::lex,
};

pub mod ast1;
pub mod parsing;
pub mod pretty;
pub mod tokens;

#[derive(Debug)]
pub struct Error {
    pub reason: Box<str>,
    pub at: Span,
    pub note: Option<(Span, Box<str>)>,
}

impl Error {
    pub fn ouch(reason: impl Into<String>, at: Span) -> Result<!, Self> {
        Err(Self {
            reason: reason.into().into(),
            at,
            note: None,
        })
    }

    pub fn ouch_note(
        reason: impl Into<String>,
        at: Span,
        note_msg: impl Into<String>,
        note_span: Span,
    ) -> Result<!, Self> {
        Err(Self {
            reason: reason.into().into(),
            at,
            note: Some((note_span, note_msg.into().into())),
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    pub const fn new_usize(start: usize, end: usize) -> Self {
        Self {
            start: start as u32,
            end: end as u32,
        }
    }

    pub const fn as_usize(&self) -> logos::Span {
        self.start as usize..self.end as usize
    }
}

impl From<Span> for logos::Span {
    fn from(value: Span) -> Self {
        value.start as usize..value.end as usize
    }
}

impl From<logos::Span> for Span {
    fn from(value: logos::Span) -> Self {
        Self::new(value.start as u32, value.end as u32)
    }
}

impl From<std::ops::Range<u32>> for Span {
    fn from(value: std::ops::Range<u32>) -> Self {
        Self {
            start: value.start,
            end: value.end,
        }
    }
}

#[derive(Debug)]
pub struct Sp<T> {
    pub node: T,
    pub span: Span,
}

impl<T> Sp<T> {
    pub fn new(node: T, span: Span) -> Self {
        Self { node, span }
    }

    pub fn node(self) -> T {
        self.node
    }

    pub fn as_node(&self) -> &T {
        &self.node
    }
}

impl Sp<Ustr> {
    pub fn as_str(&self) -> &str {
        &self.node
    }
}

pub trait Spanned {
    fn span(&self) -> Span;
}

impl Spanned for Span {
    fn span(&self) -> Span {
        *self
    }
}

impl<T> Spanned for Sp<T> {
    fn span(&self) -> Span {
        self.span
    }
}

pub struct LineLocs<'a> {
    lines: Vec<usize>,
    src: &'a str,
}

impl<'a> LineLocs<'a> {
    pub fn new(src: &'a str) -> Self {
        let lines = std::iter::once(0) // Include 0
            .chain(
                src.char_indices()
                    .filter_map(|(i, c)| (c == '\n').then_some(i)),
            )
            .collect();

        // println!("{lines:?}");

        Self { lines, src }
    }

    pub fn locate(&self, byte: u32) -> (u32, u32) {
        let byte = byte as usize;
        let line_num = self.lines.partition_point(|x| x < &byte).saturating_sub(1);
        let line_byte = self.lines[line_num];
        let char_pos = self.src[line_byte..byte].chars().count();
        (line_num as u32, char_pos as u32)
    }

    pub fn line_byte(&self, line: u32) -> u32 {
        self.lines
            .get(line as usize)
            .copied()
            .unwrap_or(self.src.len()) as u32
    }

    pub fn num_lines(&self) -> u32 {
        self.lines.len() as u32 - 1
    }

    pub fn src(&self) -> &str {
        self.src
    }
}

#[cfg(test)]
pub(crate) fn parse_str<T: Parse>(src: &str) -> Result<T, Vec<Error>> {
    let line_locs = LineLocs::new(src);
    let (trees, mut errs) = lex(src);
    match Parser::new(&trees, &line_locs).parse_finish() {
        Ok(v) if errs.is_empty() => Ok(v),
        Ok(_) => Err(errs),
        Err(parse_errs) => {
            errs.extend(parse_errs);
            Err(errs)
        }
    }
}
