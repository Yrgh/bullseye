use bullseye::input::{
    LineLocs, Span,
    ast1::stmt::StmtBlock,
    parsing::Parser,
    tokens::{Delimiter, Token, Tree, lex},
};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn short_bench(c: &mut Criterion) {
    c.bench_function("lex `a ( #b )`", |b| b.iter(|| lex(black_box("a ( #b )"))));
    let line_locs = LineLocs::new("");
    c.bench_function("parse inlined `{ x::x || x = x; return x }`", |b| {
        b.iter_batched(
            || {
                [
                    Tree::Group(Delimiter::Curly, 10, Span::new(0, 0)),
                    Tree::Leaf(Token::Ident, Span::new(0, 0)),
                    Tree::Leaf(Token::PathSep, Span::new(0, 0)),
                    Tree::Leaf(Token::Ident, Span::new(0, 0)),
                    Tree::Leaf(Token::BoolOr, Span::new(0, 0)),
                    Tree::Leaf(Token::Ident, Span::new(0, 0)),
                    Tree::Leaf(Token::MutAssign, Span::new(0, 0)),
                    Tree::Leaf(Token::Ident, Span::new(0, 0)),
                    Tree::Leaf(Token::Semi, Span::new(0, 0)),
                    Tree::Leaf(Token::KwReturn, Span::new(0, 0)),
                    Tree::Leaf(Token::Ident, Span::new(0, 0)),
                ]
            },
            |trees| {
                let _ = Parser::new(&trees, &line_locs, &mut Default::default()).parse_finish::<StmtBlock>();
            },
            BatchSize::SmallInput,
        )
    });
}

const LONG_SRC: &str = include_str!("../ex_long.bull");

fn long_bench(c: &mut Criterion) {
    let line_locs = LineLocs::new(LONG_SRC);
    c.bench_function("lex long", |b| b.iter(|| lex(black_box(LONG_SRC))));
    let (trees, errs) = lex(LONG_SRC);
    assert!(errs.is_empty(), "errs={errs:#?}");
    c.bench_function("parse long", |b| {
        b.iter(|| {
            let _ = Parser::new(&trees, &line_locs, &mut Default::default()).parse_finish::<StmtBlock>();
        })
    });
}

criterion_group!(benches, long_bench, short_bench);
criterion_main!(benches);
