use std::io::Read;

use bullseye::input::{
    Error, LineLocs, Spanned, ast::expr::Expr, parsing::Parser as TkParser, tokens::{DisplayWithSrc, lex},
};
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    // #[arg(long, short, )]
    // output: String,
    #[arg(value_name = "FILE")]
    input: Option<String>,
}

fn print_err(e: Error, line_locs: &LineLocs) {
    let (line, col) = line_locs.locate(e.at.start);
    eprintln!("error at {line}:{col}: {}", e.reason);
    // Display text citations for small errors
    if line_locs.locate(e.at.start).0 == line {
        let line_byte = line_locs.line_byte(line);
        let next_line = line_locs.line_byte(line + 1);
        let full_quote = line_locs.src()[line_byte..next_line].trim();
        let pos = line_byte + (full_quote.len() - full_quote.trim_start().len());
        eprintln!(
            "    {}\n    {}{}",
            full_quote.trim(),
            " ".repeat(e.at.start - pos),
            "^".repeat(e.at.len())
        );
    }
}

fn main() {
    let args = Args::parse();
    let src = if let Some(path) = args.input {
        match std::fs::read_to_string(&path) {
            Ok(src) => src,
            Err(e) => {
                eprintln!("error reading input: {e}");
                std::process::exit(1);
            }
        }
    } else {
        let mut out = String::new();
        match std::io::stdin().read_to_string(&mut out) {
            Ok(_) => out,
            Err(e) => {
                eprintln!("error reading input: {e}");
                std::process::exit(1);
            }
        }
    };

    let line_locs = LineLocs::new(&src);

    println!("source has {} lines\n", line_locs.num_lines());

    let tokens = match lex(&src) {
        Ok(tokens) => {
            println!(
                "{:#}",
                DisplayWithSrc {
                    trees: &tokens,
                    line_locs: &line_locs,
                }
            );
            tokens
        }
        Err(e) => {
            print_err(e, &line_locs);
            std::process::exit(1);
        }
    };

    let end = line_locs.src().len()..line_locs.src().len();
    let p = TkParser::new(
        &tokens,
        &line_locs,
        tokens.first().map(|t| t.span()).unwrap_or(end.clone()),
        end,
    );

    match p.parse_finish() {
        Ok(expr) => {
            let expr: Expr = expr;
            println!("expr: {expr:#?}")
        }
        Err(errs) => {
            for e in errs {
                print_err(e, &line_locs);
            }
            std::process::exit(1);
        }
    }
}
