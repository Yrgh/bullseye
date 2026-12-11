use logos::{Logos, Span};

use crate::input::{Error, LineLocs, Spanned};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Delimiter {
    Paren,
    Square,
    Curly,
}

impl Delimiter {
    pub fn open(&self) -> &'static str {
        match self {
            Self::Paren => "(",
            Self::Square => "[",
            Self::Curly => "{",
        }
    }

    pub fn close(&self) -> &'static str {
        match self {
            Self::Paren => ")",
            Self::Square => "]",
            Self::Curly => "}",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Tree {
    Leaf(Token, Span),
    Group(Delimiter, Vec<Tree>, Span),
}

impl Tree {
    pub fn display_with_src(
        &self,
        line_locs: &LineLocs<'_>,
        f: &mut std::fmt::Formatter,
    ) -> std::fmt::Result {
        if f.alternate() {
            self.fmt_pretty(line_locs, f, 0)
        } else {
            self.fmt_compact(line_locs, f)
        }
    }

    fn fmt_compact(
        &self,
        line_locs: &LineLocs<'_>,
        f: &mut std::fmt::Formatter,
    ) -> std::fmt::Result {
        let src = line_locs.src();
        match self {
            Tree::Leaf(_, span) => f.write_str(&src[span.start..span.end]),
            Tree::Group(_, children, span) => {
                let (open, close) = delims(src, span);
                f.write_str(open)?;
                for (i, child) in children.iter().enumerate() {
                    if i > 0 {
                        f.write_str(" ")?;
                    }
                    child.fmt_compact(line_locs, f)?;
                }
                f.write_str(close)
            }
        }
    }

    fn fmt_pretty(
        &self,
        line_locs: &LineLocs,
        f: &mut std::fmt::Formatter,
        depth: usize,
    ) -> std::fmt::Result {
        let src = line_locs.src();
        let indent = "  ".repeat(depth);
        let (line, col) = line_locs.locate(self.span().start);

        match self {
            Tree::Leaf(tok, span) => {
                writeln!(
                    f,
                    "{indent}{:?} - {:?} @ {}:{}",
                    &src[span.start..span.end],
                    tok,
                    line + 1,
                    col + 1
                )
            }
            Tree::Group(d, children, span) => {
                let (open, close) = delims(src, span);
                writeln!(f, "{indent}{open} - {:?} @ {}:{}", d, line + 1, col + 1)?;
                for child in children {
                    child.fmt_pretty(line_locs, f, depth + 1)?;
                }
                writeln!(f, "{indent}{close}")
            }
        }
    }
}

fn delims<'s>(src: &'s str, span: &Span) -> (&'s str, &'s str) {
    let text = &src[span.start..span.end];
    let mut chars = text.char_indices();
    match (chars.next(), chars.next_back()) {
        (Some((_, o)), Some((ci, _))) => (&text[..o.len_utf8()], &text[ci..]),
        _ => ("", ""),
    }
}

impl Spanned for Tree {
    fn span(&self) -> Span {
        match self {
            Self::Leaf(_, sp) | Self::Group(_, _, sp) => sp.clone(),
        }
    }
}

pub struct DisplayWithSrc<'a> {
    pub trees: &'a [Tree],
    pub line_locs: &'a LineLocs<'a>,
}

impl<'a> std::fmt::Display for DisplayWithSrc<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for tree in self.trees {
            tree.display_with_src(self.line_locs, f)?;
        }
        Ok(())
    }
}

#[derive(Logos, Debug, Clone, Copy, PartialEq)]
#[logos(skip r"[ \t\r\n\f]+")] // whitespace
#[logos(skip(r"//[^\n]*", allow_greedy = true))] // line comments
#[logos(skip r"/\*[^*]*\*+(?:[^/*][^*]*\*+)*/")] // block comments
pub enum Token {
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LCurly,
    #[token("}")]
    RCurly,
    #[token("[")]
    LSquare,
    #[token("]")]
    RSquare,

    // --- Keywords
    #[token("as")]
    KwAs,
    #[token("catch")]
    KwCatch,
    #[token("catch!")]
    KwCatchBang,
    #[token("ctx")]
    KwCtx,
    #[token("drop")]
    KwDrop,
    #[token("else")]
    KwElse,
    #[token("enum")]
    KwEnum,
    #[token("ext")]
    KwExt,
    #[token("fn")]
    KwFn,
    #[token("if")]
    KwIf,
    #[token("iface")]
    KwIface,
    #[token("Implr")]
    KwImplr,
    #[token("in")]
    KwIn,
    #[token("let")]
    KwLet,
    #[token("mut")]
    KwMut,
    #[token("new")]
    KwNew,
    #[token("null")]
    KwNull,
    #[token("own")]
    KwOwn,
    #[token("pkg")]
    KwPkg,
    #[token("return")]
    KwReturn,
    #[token("self")]
    KwSelf,
    #[token("struct")]
    KwStruct,
    #[token("throw")]
    KwThrow,
    #[token("type")]
    KwType,
    #[token("unsafe")]
    KwUnsafe,
    #[token("while")]
    KwWhile,
    #[token("_")]
    KwWild,
    #[token("yield")]
    KwYield,
    // --- Other words
    #[regex("[a-zA-Z][a-zA-Z_0-9]*|[a-zA-Z_][a-zA-Z_0-9]+")]
    Ident,
    #[regex("#[a-zA-Z][a-zA-Z_0-9]*")]
    GenAccess,
    #[regex(r#""([^"\\]|\\.)*""#)]
    Quoted,
    #[regex(r#""([^"\\]|\\.)*"#)]
    UnterminatedString,
    #[regex(r#"-?[0-9]+(\.[0-9]+)?"#)]
    Number,

    // --- Symbols
    #[token("=")]
    MutAssign,
    #[token("&=")]
    ZerAssign,

    #[token("&&")]
    BoolAnd,
    #[token("||")]
    BoolOr,

    #[token(",")]
    Comma,
    #[token(";")]
    Semi,
    #[token(":")]
    Colon,
    #[token("::")]
    PathSep,
    #[token(".")]
    MemberSep,

    #[token("?")]
    BubbleUp,

    #[token("@@")]
    AttrPre,
    #[token("@!")]
    AttrIn,
}

impl Token {
    fn opener(&self) -> Option<Delimiter> {
        match self {
            Self::LParen => Some(Delimiter::Paren),
            Self::LSquare => Some(Delimiter::Square),
            Self::LCurly => Some(Delimiter::Curly),
            _ => None,
        }
    }

    fn closer(&self) -> Option<Delimiter> {
        match self {
            Self::RParen => Some(Delimiter::Paren),
            Self::RSquare => Some(Delimiter::Square),
            Self::RCurly => Some(Delimiter::Curly),
            _ => None,
        }
    }
}

pub fn lex(src: &str) -> Result<Vec<Tree>, Error> {
    let mut lex = Token::lexer(src);

    let mut stack: Vec<(Delimiter, usize, Vec<Tree>)> = Vec::new();
    let mut current = Vec::new();

    while let Some(lex_next) = lex.next() {
        let (tok, span) = match lex_next {
            Ok(tk) => (tk, lex.span()),
            Err(_e) => Error::ouch("idk", lex.span())?,
        };

        if tok == Token::UnterminatedString {
            Error::ouch("unterminated string", span)?;
        }

        if let Some(d) = tok.opener() {
            stack.push((d, span.start, std::mem::take(&mut current)));
        } else if let Some(d) = tok.closer() {
            match stack.pop() {
                Some((open, start, parent)) if open == d => {
                    let children = std::mem::replace(&mut current, parent);
                    current.push(Tree::Group(d, children, start..span.end));
                }
                Some((_, start, _)) => {
                    Error::ouch_note(
                        "mismatched closing delimiter",
                        span,
                        "this is the opening",
                        start..start + 1,
                    )?;
                }
                None => Error::ouch("unexpected closing delimiter", span)?,
            }
        } else {
            current.push(Tree::Leaf(tok, span));
        }
    }

    match stack.pop() {
        Some((_, start, _)) => Error::ouch("unclosed delimiter".to_owned(), start..start + 1)?,
        None => Ok(current),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pretty(src: &str) -> String {
        let line_locs = LineLocs::new(src);
        match lex(src) {
            Ok(trees) => format!(
                "{:#}",
                DisplayWithSrc {
                    trees: &trees,
                    line_locs: &line_locs
                }
            ),
            Err(e) => format!("{e:?}"),
        }
    }

    fn compact(src: &str) -> String {
        let line_locs = LineLocs::new(src);
        let trees = lex(src).expect("lex failed");
        format!(
            "{}",
            DisplayWithSrc {
                trees: &trees,
                line_locs: &line_locs
            }
        )
    }

    #[test]
    fn keywords_and_idents() {
        insta::assert_snapshot!(pretty("fn foo let mut x_1 _ _a !new pkg"));
    }

    #[test]
    fn symbols() {
        insta::assert_snapshot!(pretty("= &= && || , ; : :: . ? @@ @! #gen"));
    }

    #[test]
    fn literals() {
        insta::assert_snapshot!(pretty(r#"42 -7 3.14 "hello" "esc\"aped""#));
    }

    #[test]
    fn comments_skipped() {
        insta::assert_snapshot!(pretty("a // line\nb /* block\n * more */ c"));
    }

    #[test]
    fn nested_groups() {
        insta::assert_snapshot!(pretty("f(a, [b, {c}]) { x; }"));
    }

    #[test]
    fn multiline_positions() {
        insta::assert_snapshot!(pretty("a\n  b\n\n    c"));
    }

    #[test]
    fn compact_display() {
        insta::assert_snapshot!(compact("f(a, [b, {c}])"));
    }

    #[test]
    fn errors() {
        insta::assert_snapshot!("unterminated_string", pretty(r#""oops"#));
        insta::assert_snapshot!("unclosed", pretty("(a"));
        insta::assert_snapshot!("unexpected_close", pretty("a)"));
        insta::assert_snapshot!("mismatched", pretty("(a]"));
        insta::assert_snapshot!("unknown_char", pretty("a $ b"));
    }
}
