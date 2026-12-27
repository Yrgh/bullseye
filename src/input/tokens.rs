use logos::Logos;

use crate::input::{Error, Span, Spanned};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Delimiter {
    Paren,
    Square,
    Curly,
    Angle,
}

impl Delimiter {
    pub fn open(&self) -> &'static str {
        match self {
            Self::Paren => "(",
            Self::Square => "[",
            Self::Curly => "{",
            Self::Angle => "<",
        }
    }

    pub fn close(&self) -> &'static str {
        match self {
            Self::Paren => ")",
            Self::Square => "]",
            Self::Curly => "}",
            Self::Angle => ">",
        }
    }
}

pub enum TokenOrDelim {
    Token(Token),
    Delim(Delimiter)
}

#[derive(Debug, Clone, Copy)]
pub enum Tree {
    Leaf(Token, Span),
    Group(Delimiter, u16, Span),
}

impl Spanned for Tree {
    fn span(&self) -> Span {
        match self {
            Self::Leaf(_, sp) | Self::Group(_, _, sp) => *sp,
        }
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
    #[token("<")]
    LAngle,
    #[token(">")]
    RAngle,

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
    #[regex(r#"-?[0-9][0-9_]*(\.[0-9_]+)?"#)]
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

    #[token("..")]
    RangeExcl,
}

impl Token {
    fn opener(&self) -> Option<Delimiter> {
        match self {
            Self::LParen => Some(Delimiter::Paren),
            Self::LSquare => Some(Delimiter::Square),
            Self::LCurly => Some(Delimiter::Curly),
            Self::LAngle => Some(Delimiter::Angle),
            _ => None,
        }
    }

    fn closer(&self) -> Option<Delimiter> {
        match self {
            Self::RParen => Some(Delimiter::Paren),
            Self::RSquare => Some(Delimiter::Square),
            Self::RCurly => Some(Delimiter::Curly),
            Self::RAngle => Some(Delimiter::Angle),
            _ => None,
        }
    }

    pub fn is_ident(&self) -> bool {
        matches!(
            self,
            Self::Ident | Self::KwDrop | Self::KwSelf | Self::KwCtx | Self::KwImplr
        )
    }
}

pub fn lex(src: &str) -> (Vec<Tree>, Vec<Error>) {
    let mut lex = Token::lexer(src);

    // Pre-warm the list.
    let mut trees = Vec::with_capacity(src.len() / 6 + 12);
    // let mut trees = Vec::new();
    let mut errors = Vec::new();
    let mut push_err = |e: Result<!, Error>| {
        let Err(e) = e;
        errors.push(e);
    };

    // (delim, span_start, tree_idx)
    let mut stack: Vec<(Delimiter, u32, u16)> = Vec::new();

    while let Some(lex_next) = lex.next() {
        let (tok, span) = match lex_next {
            Ok(tk) => (tk, lex.span()),
            Err(_e) => {
                push_err(Error::ouch("idk", lex.span().into()));
                continue;
            }
        };

        let span: Span = span.into();

        if tok == Token::UnterminatedString {
            push_err(Error::ouch("unterminated string", span));
            break;
        }

        if let Some(d) = tok.opener() {
            stack.push((d, span.start, trees.len() as u16));
            trees.push(Tree::Group(d, 0, Span::new(0, 0))); // To be filled in later
        } else if let Some(d) = tok.closer() {
            'pop_loop: loop {
                match stack.pop() {
                    Some((open, start, tree_idx)) => {
                        let num_trees = trees.len() as u16;
    
                        let Some(Tree::Group(_, group_len, group_span)) =
                            trees.get_mut(tree_idx as usize)
                        else {
                            unreachable!();
                        };
    
                        *group_len = (num_trees - tree_idx).saturating_sub(1);
                        *group_span = Span::new(start, span.end);

                        if open == d{
                            break;
                        } else {
                            push_err(Error::ouch_note(
                                "unclosed delimiter",
                                span,
                                "this is the opening",
                                Span::new(start, start + 1),
                            ));
                        }
                    }
                    None => {
                        push_err(Error::ouch("unexpected closing delimiter", span));
                        break 'pop_loop;
                    }
                }
            }
        } else {
            trees.push(Tree::Leaf(tok, span));
        }
    }

    while let Some((_, start, tree_idx)) = stack.pop() {
        let num_trees = trees.len() as u16;

        let Some(Tree::Group(_, group_len, group_span)) =
            trees.get_mut(tree_idx as usize)
        else {
            unreachable!();
        };

        *group_len = (num_trees - tree_idx).saturating_sub(1);
        *group_span = Span::new(start, src.len() as u32);
        
        push_err(Error::ouch("unclosed delimiter", Span::new(start, start + 1)));
    }

    (trees, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    // fn pretty(src: &str) -> String {
    //     let line_locs = LineLocs::new(src);
    //     match lex(src) {
    //         Ok(trees) => format!(
    //             "{:#}",
    //             DisplayWithSrc {
    //                 trees: &trees,
    //                 line_locs: &line_locs
    //             }
    //         ),
    //         Err(e) => format!("{e:?}"),
    //     }
    // }

    // fn compact(src: &str) -> String {
    //     let line_locs = LineLocs::new(src);
    //     let trees = lex(src).expect("lex failed");
    //     format!(
    //         "{}",
    //         DisplayWithSrc {
    //             trees: &trees,
    //             line_locs: &line_locs
    //         }
    //     )
    // }
    //

    fn run(src: &str) -> String {
        format!("{:?}", lex(src))
    }

    #[test]
    fn keywords_and_idents() {
        insta::assert_snapshot!(run("fn foo let mut x_1 _ _a drop pkg"));
    }

    #[test]
    fn symbols() {
        insta::assert_snapshot!(run("= &= && || , ; : :: . ? @@ @! #gen"));
    }

    #[test]
    fn literals() {
        insta::assert_snapshot!(run(r#"42 -7 3.14 "hello" "esc\"aped""#));
    }

    #[test]
    fn comments_skipped() {
        insta::assert_snapshot!(run("a // line\nb /* block\n * more */ c"));
    }

    #[test]
    fn nested_groups() {
        insta::assert_snapshot!(run("f(a, [b, {c}]) { x; }"));
    }

    #[test]
    fn multiline_positions() {
        insta::assert_snapshot!(run("a\n  b\n\n    c"));
    }

    #[test]
    fn compact_display() {
        insta::assert_snapshot!(run("f(a, [b, {c}])"));
    }

    #[test]
    fn errors() {
        insta::assert_snapshot!("unterminated_string", run(r#""oops"#));
        insta::assert_snapshot!("unclosed", run("(a"));
        insta::assert_snapshot!("unexpected_close", run("a)"));
        insta::assert_snapshot!("mismatched", run("(a]"));
        insta::assert_snapshot!("unknown_char", run("a $ b"));
    }
}
