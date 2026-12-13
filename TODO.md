## Query-based pipeline
Rather than say "lex this file, parse this file, find types in this file", etc. write "find types in this file". "Find types in this file" parses the file, and parse the file lexes the file. Call once at the top, not multiple times from the bottom-up

Implement a DB caching types, file ASTs, etc. and use memoization

## Actual next steps

Get a full file parsing. That means
- Make sure to fill in all todos, leave things bare minimum
- Implement statement, item, and file parsing in that order
- Write a shit ton of tests