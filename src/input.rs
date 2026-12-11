//! Retrieving tokens from source material

use logos::Span;

#[cfg(test)]
use crate::input::{parsing::{Parse, Parser}, tokens::lex};

pub mod ast;
pub mod parsing;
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

impl<T> Spanned for Sp<T> {
    fn span(&self) -> Span {
        self.span.clone()
    }
}

pub trait Spanned {
    fn span(&self) -> Span;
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

        println!("{lines:?}");

        Self { lines, src }
    }

    pub fn locate(&self, byte: usize) -> (usize, usize) {
        let line_num = self.lines.partition_point(|x| x < &byte).saturating_sub(1);
        let line_byte = self.lines[line_num];
        let char_pos = self.src[line_byte..byte].chars().count();
        (line_num, char_pos)
    }

    pub fn line_byte(&self, line: usize) -> usize {
        self.lines.get(line).copied().unwrap_or(self.src.len())
    }

    pub fn num_lines(&self) -> usize {
        self.lines.len() - 1
    }

    pub fn src(&self) -> &str {
        self.src
    }
}

#[cfg(test)]
pub(crate) fn parse_str<T: Parse>(src: &str) -> Result<T, Vec<Error>> {
    let line_locs = LineLocs::new(src);
    let trees = lex(src).map_err(|e| vec![e])?;
    let end = src.len()..src.len();
    let next = trees.first().map(|t| t.span()).unwrap_or(end.clone());
    Parser::new(&trees, &line_locs, next, end).parse_finish()
}
