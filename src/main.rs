use std::{io::Read, time::Instant};

use bullseye::input::{
    Error, LineLocs, ast1::stmt::StmtBlock, parsing::Parser as TkParser, pretty::Printer,
    tokens::lex,
};
use clap::Parser;
use ustr::Ustr;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    // #[arg(long, short, )]
    // output: String,
    #[arg(value_name = "FILE")]
    input: Option<String>,

    #[arg(long)]
    index: Option<usize>,
}

#[salsa::db]
#[derive(Default, Clone)]
pub struct Db {
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Db {}

#[salsa::input]
pub struct SourceFile {
    pub text: String,
}

// #[derive(PartialEq)]
// pub struct Parsed {
//     pub ast: Option<StmtBlock>,
//     pub errors: Vec<Error>,
// }

fn print_err(e: Error, line_locs: &LineLocs) {
    let (line, col) = line_locs.locate(e.at.start);
    let line_human = line + 1;
    eprintln!("ERROR at {line_human}:{col}: {}", e.reason);

    if line_locs.locate(e.at.start).0 == line {
        let line_byte = line_locs.line_byte(line);
        let next_line = line_locs.line_byte(line + 1);
        let full_quote = line_locs.src()[line_byte as usize..next_line as usize].trim_end();
        let trimmed = full_quote.trim_start();
        let pos = line_byte + (full_quote.len() - trimmed.len()) as u32;

        eprintln!(
            "    {}\n    {}{}",
            trimmed,
            " ".repeat((e.at.start - pos) as usize),
            "^".repeat((e.at.end - e.at.start) as usize)
        );
    }

    if let Some((at, msg)) = e.note {
        let (line, col) = line_locs.locate(at.start);
        let line_human = line + 1;

        let line_byte = line_locs.line_byte(line);
        let next_line = line_locs.line_byte(line + 1);
        let full_quote = line_locs.src()[line_byte as usize..next_line as usize].trim_end();
        let trimmed = full_quote.trim_start();
        let pos = line_byte + (full_quote.len() - trimmed.len()) as u32;

        eprintln!(
            "    hint: at {line_human}:{col}, {msg}\n        {}\n        {}{}",
            trimmed,
            " ".repeat((at.start - pos) as usize),
            "^".repeat((at.end - at.start) as usize)
        );
    }
}

// Warm up ustr
fn warmup() {
    let _ = Ustr::from("__ustr_warmup");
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

    if let Some(index) = args.index {
        let (line, col) = line_locs.locate(index as u32);
        println!("chosen index is {}:{col}", line+1);
        return;
    }

    println!("source has {} lines\n", line_locs.num_lines());

    let start = Instant::now();
    warmup();
    println!("warmup took {}us", start.elapsed().as_micros());

    let start = Instant::now();
    let (trees, errs) = lex(&src);
    println!("lexing took {}us", start.elapsed().as_micros());

    let start = Instant::now();
    let mut expr_arena = Default::default();
    let p = TkParser::new(&trees, &line_locs, &mut expr_arena);

    match p.parse_finish() {
        Ok(stmts) if errs.is_empty() => {
            println!("parsing took {}us", start.elapsed().as_micros());
            let stmts: StmtBlock = stmts;
            println!("stmts: {}", Printer::pretty(&src, &expr_arena, &stmts));
        }
        Ok(_) => {
            println!("parsing took {}us", start.elapsed().as_micros());
            for e in errs {
                print_err(e, &line_locs);
            }

            std::process::exit(1);
        }
        Err(parse_errs) => {
            for e in errs {
                print_err(e, &line_locs);
            }

            for e in parse_errs {
                print_err(e, &line_locs);
            }
            std::process::exit(1);
        }
    }
}
