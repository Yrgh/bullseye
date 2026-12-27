# Bullseye

![License: Apache License 2.0](https://img.shields.io/badge/License-Apache_License_2.0-blue.svg)

Bullseye is a compiled language based on two main ideas:
- **Memory Safety**: No data races, or use-after-frees
- **Explicitness**: Nothing hides behind a symbol, and little happens implicitly.

No stack unwinding, no GC, *no arithmetic operators*.

## Completion status

- [x] Lexing
- [ ] Parsing
  - [x] Basic Expressions
  - [ ] Functions
  - [ ] structs
  - [ ] Files
  - [ ] Other items
- [ ] Name resolution
- [ ] Type checking
- [ ] Lifetime analysis
- [ ] Codegen
- [ ] Generics
- [ ] Attributes

## What Bullseye offers (or rather will, hopefully)

**Precision**: You get what you write. Arithmetic behaves the same way every time. Errors must be handled exhaustively. No built-in async runtimes or garbage collectors to slow you down. No deleting while iterating.

**Multi-Platform**: The language can run wherever you can get codegen to work. The meat of the standard library is opt-in, not opt-out. Nothing heavy runs alongside your program. You can manipulate raw pointers if you need.

**Memory Safety**: You don't have to worry about data races, use-after-frees, or anything of the sort.

**Zero-Cost Generics**: You can write a function once and it will be checked against bounds and *monomorphized* for any set of types you give it. On top of that, types don't have generic lifetime parameters, and explicit lifetimes are simply denoted by a few carets in your function signature.

**Macros**: You can define your own attributes that interact with raw tokens, parsed input, or even an API mid-type check to track, insert, or disable code.

## Installation & Usage

I'm not even close to having something.

If, for some reason, you want to see a block of statements parsed, you can download the source and `cargo run -- your_stmt_block.bull`.

## Hello World in Bullseye

```
// project/bin/MyBinary.bull
in pkg;

import pkg::Fmt;

group MyBinary {
    @@EntryPoint fn main() {
        // This inline attribute writes to stdout with compile-checked formatting
        @!Fmt::Println("Hello, World!");
    }
}
```

## Structure

A file is made of 4 components, in order:
- `in` statement
  - `pkg` is the "parent of all packages", so `in pkg;` indicates a file is the root of its package
- `import`s
- Primary item (e.g. `struct`, `group`, `iface`, or `enum`)
  - Name must match file name, and the item may not be marked `hide` (see below).
- Extension blocks

Items are nested within one another. You can use a special *annotation* called `@@Elsewhere` to move the declaration of a primary item to another file.

Entry points (name is irrelevant for `@@EntryPoint`, main is convention) must be parameterless functions or constructors.

`struct` fields are declared like variables in the `struct`'s scope. You can make any item private by prefixing it with `hide`.

`ext`ensions are used to inject more items into `struct`s and `enum`s, but restrict those items to only be visible if the extension is imported.

`group` is an organizational item. It is not a type and cannot be `ext`ended.

## Variables

Variables are declared with one of 4 modes:
- `own`: a value that can be moved and mutated
- `xcl`: an *exclusive* mutable borrow that destroys the value when released
- `mut`: an *exclusive* borrow permitting mutation
- `let`: an *aliased* borrow *not* permitting mutation

The distinction between mutable-exclusive borrows and immutable-aliased borrows is necessary to prevent data races and other memory safety violations.
You can have any number of readers, but only one writer, and you cannot have both readers and a writer.

## Operators

Bullseye intentionally limits the number of operators written using symbols. You cannot write `a + b`. Instead, you select the method that describes the operation *exactly*. On an overflow `strictAdd` gives an error, `wrappingAdd` wraps to the other end of the range, and `saturatingAdd` clamps to the range. Nothing is ambiguous, nothing changes between compilations. `ptrEq` and `valEq` check different things. `cmp` requires a stricter ordering than `lt` and its siblings.

`||` and `&&` remain because of their short-circuiting properties, but `!` does not. Negation is only permitted on the literals themselves.

Mut-assignment (`=`) only works when the right side is an `own` value and the left is either `mut` or `own`. The operator returns the old value as an `own`, so a swap can be written simply as `x = y = x;`

Meta-assignment (`&=`) initializes a variable or repoints a pointer. Unlike mut-assignment, it requires an uninitialized place on the left, and the mode of the place (i.e. `own`, `let`, `mut`) is reflected on the right. For borrow variables, `&=` assigns where the borrow *points*. Meta-assignment can also be used to assign a new pointer to a borrow, provided the compiler can prove the pointer is shorter-lived than the pointee.

```
// Initialization with &= assigns a pointer to the variable
mut a: I32 &= mut 0;

// Mutation with = assigns a new, owned value to the pointee
a = 1;
```

## Error handling

*Note: errors are still being conceptualized; expect changes*

Errors are attached to a signature by writing `throw <Err1, Err2...>` after the output description. Within a function, you can `throw error;` to exit early from that function.

When you call a function, you must handle any errors it may `throw` before doing anything else. There are 3 ways:
- `catch pat { ... }`: handles any errors whose types match the pattern and subtracts them from the set. It can either emit a replacement value or diverge.
- `?`: sends any remaining errors to the caller, requiring those errors appear in this function's signature.
- `unsafe catch!`: considers an error impossible, aborting the program in debug and causing UB in release, if an error is found.

Errors don't go up the stack without the function's consent. It is up to each function to exhaustively state and handle errors, so no stray ones attack your prod.

## Standard library

Bullseye keeps (will keep) a `Core` package, containing things like the integer types and common interfaces. The philosophy of `Core` is that it must work on any compile target.

`std` is a library like any other. It must be imported, and *it* provides things like standard output and UTF-8, not `Core`. It has many packages, including, but not limited to:
- `Iter` - iterators
- `Io` - file and console I/O
- `Str8` - UTF-8 strings
  - Includes string formatting, and if `Io` is imported, console output macros
- `Alloc` - default allocator, `Box`, and `Vec`
  - `Sync` - adds `Arc` and channels; depends on `Alloc`
- `Thread` - adds multithreading

## Documentation

The formal spec docs are in progress and subject to change. Tutorials will be available around launch.

## AI Policy

All LLM-generated code is verified or rewritten by a human. All documentation and tutorials are written by a human.

## Contributing

Maybe later. I'd like to work on it solo until I have something ready for demo.

## License

Distributed under [Apache License 2.0](LICENSE).
