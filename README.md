# Bullseye Spec

## Principles

4 core principles:

- **Memory safety**. It must be impossible to use-after-free or to enter a data race.
- **Explicitness**. Control flow and behavior must be described by the code, not the docs.
- **No global state**. You can share, but you have to shake hands first.
- **Extensibility**. Libraries should work across versions, but you shouldn't have to hack your way into adding onto the ones you import.

**This means:**

No panics and unexceptional errors. A problem has to be solved by someone, and everyone it interrupts has to have a say.

Very few syntactic operators. All of your favorite arithmetic and bitwise operators, among others, are limited to function calls. Instead of `a + b`, write `a.add_wrapping(b)`, or `a.add_saturating(b)`, or `a.add_strict(b)`, to ensure you get exactly the behavior you expect.

The only global data is constant. No `static`s. Instead, context is handed around like candy.

The orphan rule is a lot less restrictive.

## Comments

What good is a language without comments? Not that bad, but still. The syntax for line comments is `// ...`, and `/# ... #/` for blocks. Nested block comments *will not* work as expected, as the first closing will end the comment, no matter how many openings are present.

## Modules

Every item defines its own module of the same name, which you can enter from within the same crate using `mod in OutputName`. The module created will not include generics.

There are no inherent `impl`s or `trait`s.

## Generics

The basic syntax is `item[Type1, Type2]`.

A generic not marked with `for` is abstract. `fn foo[A]` needs manual implementation, and may or may not exist for a given `A`, even if that type satisfies all `where` bounds. A generic marked with `for` is not. `fn bar[for B]` will be implemented for every `B` that satisfies the `where` bounds, no implementation necessary.

`struct`s, `enum`s, `vtable`s, and `concept`s are non-specializable; every generic parameter must be marked with `for`.

Generics are constrained by `where` clauses, which check that an item (or multiple) exists.

Generics are not inherited from parents; each item starts its list from scratch.

In a the definition of an item, you can prefix any generic type with `*` to insert a `where` bound to include it.

When referring to a specific generic instantiation of a generic item, if an argument can be inferred, e.g. from the function signature, you can omit an argument with `_`, or all of them with `___`. In `where` clauses, you can do the same, but only to `for` arguments.

### `with` blocks

`with` blocks are syntactic sugar useful for defining many similarly-generic items. They define a set of generics and where bounds that get prefixed to any item inside. They are not allowed to include `mod`s or other `with` blocks.

Example:
```
with[for T] where Clone[T] {
    // Actually defined as pub fn clone2[for T](let this: T) return (T, T) where Clone[T]
    pub fn clone2(let this: T) return (T, T) {
        (this.clone(), this.clone())
    }
}
```

### Functions in generics

In generics, callable types use the following special syntax: `access_mode fn[QueryType](params...) yield/return Output throw Errors`, for example `own fn[T](mut X) return X` or `def<acc> fn[Q]() yield def<acc> Y throw <Z>`.

Any function that `return`s can be used where `yield def` or `yield own` is expected.

When you define a closure, if it borrows from the environment, you must prefix the definition with `mut` or `let` as appropriate. See subsequent notes about `Owned` for why.

### `Owned` and `Sized`

`Sized` says that a type has a compile-time-known, fixed size, whether it be large, small, or zero. `Sized/Size` is a constant describing said size. Structs containing a non-`Sized` field are non-`Sized` (but structs can only contain one non-`Sized` field). Pointers and `remote` borrows are always `Sized`.

`Owned` says that a type has an unbounded lifetime. `Owned` is only unimplemented for `remote` borrows and types containing non-`Owned` fields. Types that do not implement `Owned` must exist strictly as a borrow, and thus cannot be `return`ed or moved. See more about `remote` borrows [here](#memory-model).

By default, there is a hidden `Sized[T]` and `Owned[T]` for each generic argument that appears as `def`-accessed, `own`-accessed, `return`ed, or `throw`n. On struct and enum declarations, `Sized[T]` is implied on every generic. To omit these implicit bounds, you would write `?Sized[T]`. The same is true for `Owned`. You can also add these bounds yourself should the function body require them.

### Higher-ranked bounds *(FUTURE)*

In `where` clauses, you can use `for[T where ...]` to denote higher-ranked bounds. Higher-ranked bounds allow you to make claims like "F can be called with *any* type where `Clone` is defined", which can be expressed as `for[A where own fn[F](A), Clone[A]]`.

To define a higher-ranked closure, you can use similar syntax: `for[A where Clone[A]] |val: A| ...`. The callable produced will satisfy the bound above.

## Concepts and implementations

A `concept` is a marker used to group several generic items together like a trait. A `concept` must be generic.

Implementing a function looks like `impl[Params] fn foo[Args]() {}`. If the function has generic `for` parameters, those must appear similarly in the signature. The same applies for type aliases and constants.

To express value modes (see below), you prefix the name with `def<acc>`, e.g. `for def<acc>`.

Implementation coherence is syntax-only. Bounds are not checked.

## Errors

After the return type of a function, you may attach `throw <Err1, Err2...>` to specify the possible failures of the function. Unlike other languages with this kind of error handling, you *must* handle an error explicitly, with one (or more, chained) of the following methods:

- Bubble operator (`?` postfix) after the call sends any errors upward, requiring either:
  - The errors list being bubbled is included in the error type of the outer function
  - The errors list of the outer function contains one element, and all errors being bubbled can be converted using `into` or unsized-coerced.
- `catch pattern { ... }` after the call will remove matching errors from the list. The block must either diverge or produce the ok value.
- `catch pattern { ... }` (catch all) works similarly to the previous one, but catches all errors, and the binding must be irrefutable. Errors that don't match exactly will get `into`'d.

Error sets are a similar but different category of types called `throw types`. They are denoted by a comma-separated list delimited in angle brackets. These types cannot be stored in variables, given to non-throw aliases, or given as non-throw generic parameters. Error sets are unordered and flatten into others with deduplication, so `<A, <B, C>>` and `<B, C, A>` are both equivalent to `<A, B, C>`, and vice versa. 

When you have generic errors, the argument syntax must be prefixed with `throw`, and the same is true for type aliases, e.g. `throw type ErrorIdentity[for throw E] = E;`

You can produce an error with `throw expr;`, similar to a `return` statement.

Errors show up in many common functions, including `array::get` throwing `OutOfBoundsError`, and `Option::unwrap` throwing `UnwrapNoneError`.

## Memory model

Parameters, variables and `yield`ed return types are identified by one of 4 **access modes**:
- `def`: read-only, owned
  - *Not allowed for as a generic parameter, remote mode, or yield mode, only as a binding mode. Use `own` instead.*
- `own`: read-write, owned
- `let`: read-only, borrowed with aliasing
- `mut`: read-write, borrowed exclusively

`def` and `own` implicitly convert between one another. When calling methods, `let` or `mut` may be added.

Return types that aren't `yield`ed are implicitly and unchangably `own`ed.

`remote` allows you to refer to an access mode as a type. `remote own T` is identical to `T`, but `remote mut T` and `remote let T` are distinct. One useful example is optional references. In Rust, you would write `-> Option<&T>`, but in Bullseye you would write `yield let Option[remote let T]`. Because `return`ed values have the `own` qualifier, non-`Owned` types must be `yield`ed with `mut` or `let`.

To declare a variable, you use one of the above access modes. If the access mode is generic, use `def<mode>`. When declaring a variable with patterns, use `def` on the outside and add an access mode to each binding (e.g. `def (def a, mut b) = (a, mut b);`).

Functions that `yield` instead of `return` must have exactly one `yield` per execution path. Once the `yield`ed *projection* is dropped, the function will resume after the `yield`. After a `yield`, no `throw`s or bubble-ups (`?`) may appear.

### Signalling borrow source

In a function that `yield`s, you may have borrowed arguments where the lifetime is not relevant to the output. In that case, you can indicate which are relevant by suffixing the access modes of the arguments and the return type with a `^`. `def` and `own` are ignored when error source is concerned.

If no caret is present on the output access mode, it is implied on the output and all borrowed inputs. A caret on an argument of a function that `return`s, or one that `yield`s a non-caret-adorned access mode is an error. It is also an error if carets are specified and the output's lifetime *may* depend on an argument without a caret.

For example:
```
// baz is irrelevant in the output, but a caller cannot see that
fn foo(mut bar: B, mut baz: B) yield mut B {
    baz = bar.clone();
    yield mut bar;
}

// now it is explicit
fn foo(mut^ bar: B, mut baz: B) yield mut^ B {
    baz = bar.clone();
    yield mut bar;
}
```

## Concurrency

Core defines a concept called `Send` that says it is legal to move a value across thread boundaries. It is automatically implemented, but can be manually `impl`'d with the `unsafe` keyword. If you need to unimplement it, you can use `PhantomLocal` to mark the type as `!Send`. If a type has any `!Send` fields, it becomes `!Send`. Similarly, `Sync` determines whether a value can be shared among multiple threads at once. `PhantomUnsynchronized` will mark the type as `!Sync`.

I am heavily against using interior mutability in Bullseye. It is necessary sometimes, sure, but I'm not going to add `Mutex`es or `RefCell`s to std. I will include and encourage channels and `Arc`. Channels come in 5 forms: `open` (mpmc), `funnel` (mpsc), `broadcast` (spmc, cloned to each consumer), `closed` (spsc), and `oneshot` (spsc, single-message). Channels should be preferred for communication between jobs (whether across threads or across async units). `Arc` provides *immutable*, reference-counted, thread-sharable access to a single value.

## Constants and unfortunate global state

Constants are declared with `const NAME: Type = expr;`. They must be `Send`, `Sync`, and `Copy`, and the initializer must be a `const` expression, i.e. one that can be evaluated a compile time. Constants are shared among all threads.

Constant expressions cannot contain calls to functions that are not marked `const`. Declaring a function `const` requires its entire body be a constant expression. Generics cannot have conditional-`const`, but if an `impl` is `const`, concrete usages of said `impl` are `const`, even if the original function doesn't say so. 

In some cases, such as allocators, you do need some mutable global state, which can be done by using `const unsafe mut NAME: Type = expr;` instead. Access to unsafely-mutable globals can only be done through raw pointers (`*mut T` and `*const T`), which have zero prevention of racy reads and writes.

## `ctx`

Both of the above are keywords that can be used instead of a name as the first parameter (or first two) of a function.

The `ctx` parameter must be either `mut` or `let`, with any type, or `def`, with a cloneable type, however `own` is not allowed. If the `ctx` from the caller's scope can be passed as the `ctx` for the callee, the argument can be elided.

Like any other `mut` passed to a function, because `ctx` is still available to the callee on an error, it is inadvisable to have a fallible function perform partial updates to its `ctx`. Prefer to move `ctx` mutation to an infallible function.

In practice `ctx` can be used for things that previously relied on global state, such as allocators or other app state.

### Allocators

Every container such as `Box` contains an allocator argument in its generics, which it will store. Core does not provide a default allocator, but std does.

## `this`

`this` allows a function to be called in method notation, e.g. `fn foo(let this: A, own bar: B)` can be called as `a.foo(bar)`. The function can be called with method notation iff:
- It is defined in this scope
- It is explicitly imported
- It is imported with `as _`
- Its *containing module* is in scope.

If multiple apply, the one that appears first on the above list takes precedence. If that doesn't solve the ambiguity, an error will be raised.

## Operators

Writing my own code, I often found using arithmetic to be rare, and when I had to I often reached for the explicitly named ones. The language assumes users will prefer logic-based programs to math-based.

The major exceptions to the removed operators are `&&` and `||`, which are included for their ability to concisely express short circuiting.

Most operations fall into one of the following categories: `_wrapping`, `_saturating`, `_checked`, or `_strict`. In the case of `_strict`, those functions will throw `OverflowError`. `_checked` will return an `Option[T]` over the result.

One big distinction I wanted to make in Bullseye was value vs pointer equality. Different languages have it different ways, and sometimes you'd rather the one over the other. In Java, `==` is pointer equality, with value equality being a method. In Rust, it's the other way around. No `==`, no confusion. `val_eq` is value equality. `ptr_eq` is pointer equality.

### Access, ranges, and indexing

Path separators are `::`, like in Rust, and field/methods are accessed through `.`. When calling methods, the compiler may automatically convert the access mode.

Ranges look identical to Rust.

There is no indexing operator (`[]` in Rust). Use explicit methods like `get`.

### Full list

- Boolean: `||`, `&&`
- Access: `/`, `.`
- Ranges: `..`, `..=`
- Assignment: `=`
- Error handling: `?`, `catch ...`
- Function calling: `()`

## Enums and dynamic dispatch

Enums are types that exist in one or more states, with each state being its own type. Enums can be `match`ed against, requiring exhaustive patterns. An enum is defined using the `enum` keyword and a comma-separated list of type names.

```
// Approximate standard library excerpt.
enum Option[for T] {
    Option/Some[T], Option/None
}

// In actuality, these exist outside of Option's mod
mod in Option {
    pub struct Some[for T](pub T) where ?Owned[T];
    pub struct None;
}

pub fn some[~acc, for T](acc this: T) yield acc Option[T] where ?Owned[T] {
    yield def<acc> Option/Some(this) as Option[T];
}
```

VTables must be declared manually using `vtable VTable for T where ... { ... }`. In the braces is a comma-separated list of functions generic over `T`, where `T` must only be present in the signature as the `this` parameter, in a position that accepts unsized types. Functions without a `this` parameter, whose `this` parameter demand a sized `T`, or that include `T` in the other parameters or in the return type are not allowed.

VTables are unsized, meaning they cannot be function parameters, local variables, or struct fields unless wrapped in a pointer type. Pointers to vtables are fat, including both data and table pointers.

## Core vs std philosophy

Core is the bare-bones types of the language: your `u32`, your `into`, your operators. There are only three ways to join the core club:
- Be impossible to provide by a user
- Be used by the compiler
- Be used by something else in core

Outside of core, everything must be user-replicable. The standard library exists for convenience atop core, so you can touch bare metal or gaze into the inner workings (I know I like to).

### Arrays and slices

Arrays and slices use `array[T; N]` and `array[T..]`, respectively. They share one module. String slices are defined in std, not core, as a UTF-8 wrapper around `array[u8..]`.