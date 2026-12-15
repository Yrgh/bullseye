# Bullseye Informal Semi-Formal Official Spec

Put a few more buzzwords in the title.

## Comments

What good is a language without comments? Not that bad, but still. The syntax for line comments is `// ...`, and `/* ... */` for blocks. Nested block comments *will not* work as expected, as the first closing will end the comment, no matter how many openings are present.

## Structure and publicity

A file contains an `in` statement, the `import`s, the primary item with the same name of the file, not marked `hide`, and any number of `ext` *blocks*, in that order.

The primary item may be a `group`, `struct`, `enum`, or `iface`.

To declare an item that is defined in another file, you write @@Elsewhere, optionally with a path, on the name-only declaration. For example: `@@Elsewhere struct Foo;` or `@@Elsewhere("Path/From/Here") hide enum Bar;`. This form does not include generics. If no path is specified, it tries "./Name.bull" and "Name/Name.bull". If it does not find *exactly* one, it errors.

An `ext` block is used to enter the scope of any item to add more items to it, gated by the extension being imported. They are written as `ext ItemName as ExtensionName`.

In the same file in which `ItemName` is declared, `ExtensionName` may be omitted. This is called a self-extension.

Extensions can be defined simply as `ext ExtensionName;` as an item. Extension items cannot be generic, but the extension block can, by attaching the generics after the `ext` keyword. You cannot create an extension block for an extension defined from another package.

Extension blocks for the same extension are coherence-checked per item. You can have multiple blocks for a given `(type, extension)` pair, but an item must only appear once. This check ignores `@@Require` bounds.

When an extension is imported with `use`, everything it provides comes into scope. If extensions come into name conflicts with the self-extension or other imported extensions, you will be required to use `[Type as Extension]` instead of `Type` in the path, and will be unable to use method syntax.

By default, all items are public. To mark an item private, use `hide`. Items marked `hide` are only accessible in the same or identical extension blocks. For example, two self-extensions of the same type can access each other's `ext`.

To declare a `struct`, use syntax like the following:
```
struct Name {
    own field1: Type1;
    mut borrowed_field2: Type2;
    
    // Besides field declarations, other items within the struct body behave as if in a self-extension
    fn ctor(new this: Name, own field1: Type1, mut field2: Type2) yield new mut Name {
        this.field1 &= field1;
        this.borrowed_field2 &= field2;
    }
}
```

There are two access operators:
- `::` - Static access. Includes things like referring to functions, imports.
- `.` - Runtime access. Includes field access and method *calls*.

### Constructors and `new`

Declaring a constructor or factory function involves 3 things:
- The first argument must be a non-destructuring binding with `new` instead of an access mode. If the function is a method, `self` appears as the *second* argument.
- `return` or `yield` in the signature must be followed immediately by `new` (e.g. `return new T` or `yield new #am T`). The type of the returned/yielded value must match the type of the `new` argument.
- `return` and `yield` statements must contain no value, and at the time of the yield/return, the entirety of the `new` argument must be initialized.
    - Initialization must be done exactly once on each execution path, using either emplacement-new or meta-assignment.

Constructors can't be used as normal functions., their usage must be helped with a `new` expression. There are two forms:
- *stack-new*: `new Thing::functionCall()` or `new thing.methodCall()`
    - Returns the new value.
    - If the constructor yields, you must suffix `new` with the yield mode (e.g. `new let` or `new mut`)
- *emplace-new*: `new (in ...) Thing::functionCall()` or `new (in ...) thing.methodCall()`
    - `...` should be replaced by a `new` value (after which it becomes a `mut`), or `mut unsafe null? T`
    - Returns a `mut` to the new value. If the constructor yields, you must specify like you would for stack-new, and the returned value inherits that access mode.

For example:
```
struct I32Wrap {
    hide own x: I32;
    
    fn ctor(new this: I32Wrap, x: I32) return new I32Wrap {
        // self.x is currently considered empty
        this.x &= x; // self.x is now considered mut
        return; // accepted, because all fields are mut
    }
}

// ...

own w = new I32Wrap::ctor(10);
```

### Destructors and leaking

By default, a struct will drop every variable with no extra handling in a process called default-dropping. Default-dropping can have its behavior modified, or can be disabled, but only within the same file as the item was declared.

To modify default-drop behavior, you write a function with the following special signature: `fn drop(mut self: SelfTy)`. Nothing about it may differ. Within the function body, you can do any cleanup you wish. `drop` 

To disable default-drop, you can write the same function but with `= null;` instead of a body.

If a generic type would be default-dropped, for example when a variable goes out of scope, and it is possible that `drop` does not exist, then the compiler raises an error.

There is only a guarantee a value will be dropped *at most* once. A value may be leaked. The easiest way to leak a value is with `Mem::forget(value);`. `Mem::forget` does not work on borrows.

## Unsafe

The `unsafe` keyword is used to describe actions that *may* violate language-level invariants, with the author assuming the risk and responsibility of making sure those invariants are upheld in practice.

There are three original sources of unsafety:
- `rawptr` reads/writes
- `unsafe null?` assumptions as initialized
- `unsafe catch!`

`rawptr mut T` and `rawptr let T` are mutable and immutable pointers to a given type, respectively. They can be created from the appropriate `let` or `mut` value with the `rawptr` prefix operator. They have methods to transform them, change their types without checking, and access them. Turning them back into real borrows requires an `unsafe` block surrounding the relevant method call.

`unsafe null? T` indicates that a value may or may not be initialized, and the compiler will not check. You can assume its initialization status to access it as a `mut`, `let`, or `own` using `assume_init`, but that operation must be done in an `unsafe` block. You can also convert to and from a `new` value with `as new` and `as unsafe null?`, respectively. The `null` value can be used during meta-assignment to represent an uninitialized state.

`unsafe catch!` asserts that an error (see below) may never happen. This is checked on debug builds, turning an error into an abort. On release builds, it is immediate UB.

Functions with preconditions that may lead to violations of memory rules should be marked `unsafe` as well.

## Errors

After the return type of a function, you may attach `throw <Err1, Err2...>` to specify the possible failures of the function. Unlike other languages with this kind of error handling, you *must* handle an error explicitly, with one (or more, chained) of the following methods:

- Bubble operator (`?` postfix) after the call sends any errors upward, requiring either:
  - The errors list being bubbled is included in the error type of the outer function
  - The errors list of the outer function contains one element, and all errors being bubbled can be converted using `into` or unsized-coerced.
- `catch pattern { ... }` after the call will remove matching errors from the list. The block must either diverge or produce the ok value.

Error sets are a similar but different category of types called `throw types`. They are denoted by a comma-separated list delimited in angle brackets. These types cannot be stored in variables, given to non-throw aliases, or given as non-throw generic parameters. Error sets are unordered and flatten into others with deduplication, so `<A, <B, C>>` and `<B, C, A>` are both equivalent to `<A, B, C>`, and vice versa. 

You can produce an error with `throw expr;`, similar to a `return` statement.

Errors show up in many common functions, including `array::get` throwing `OutOfBoundsError`, and `Option::unwrap` throwing `UnwrapNoneError`.

## Memory model

See notes in [[Ownership Models#Hylo]].

Parameters, variables and `yield`ed return types are identified by one of 3 **access modes**:
- `own`: read-write, pass-by-value
- `let`: read-only, borrowed with aliasing
- `mut`: read-write, borrowed exclusively

The core idea behind these 3 is aliasing xor mutability. If you have a mutable borrow, it must be the only borrow. You can have any number of immutable borrows, but only if you have no mutable borrows. This prevents many classes of bugs, including data races and removing while iterating.

Return types that aren't `yield`ed are implicitly and unchangably `own`ed.

To refer to generic access modes, prefix the name with `#`. Generic access modes adopt a principle of least-permissiveness. Possible choices:
- `let|mut`: immutable + exclusive
- `mut|own`: mutable + pass-by-value
- `let|mut|own`: immutable + pass-by-value

Functions that `yield` instead of `return` must have exactly one `yield` per execution path. Once the `yield`ed *projection* is dropped, the function will resume after the `yield`. After a `yield`, no `throw`s or bubble-ups (`?`) may appear.

`let` and `mut` can be *reborrowed*, allowing you to pass a `let` or `mut` into a function without losing access outside.

### Signaling borrow source

In a function that `yield`s, you may have borrowed arguments where the lifetime is not relevant to the output. In that case, you can indicate which are relevant by suffixing the access modes of the arguments and the return type with a `^`. `own` is ignored when borrow source is concerned.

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

Core defines two auto-pos-unsafe interfaces called `Send` and `Sync`. `Send` that says it is legal to move a value across thread boundaries. `Sync` says that it's legal to share a `let` across thread boundaries.

I am heavily against using interior mutability in Bullseye. It is necessary sometimes, sure, but I'm not going to add `Mutex`es or `RefCell`s to std. I will include and encourage channels and `Arc`. Channels come in 5 forms: `open` (mpmc), `funnel` (mpsc), `broadcast` (spmc, cloned to each consumer), `closed` (spsc), and `oneshot` (spsc, single-message). Channels should be preferred for communication between jobs (whether across threads or across async units). `Arc` provides *immutable*, reference-counted, thread-shareable access to a single value.

## Constants and unfortunate global state

Constants are declared just like variables, just with `const` as the access modifier. They must be `Send`, `Sync`, and `Copy`. Constants are shared among all threads.

In some cases, such as allocators, you do need some mutable global state, which can be done by using `const unsafe mut NAME: Type = expr;` instead. Access to unsafely-mutable globals can only be done through raw pointers (`rawptr mut T` and `rawptr let T`), which have zero prevention of racy reads and writes.

## `ctx`

The `ctx` parameter must be the last parameter of a function or method, and aeither `mut` or `let`, with any type, `own` is not allowed. If the `ctx` from the caller's scope can be passed as the `ctx` for the callee, the argument can be elided. `ctx` does not restrict the lifetime of the output unless explicitly specified.

Like any other `mut` passed to a function, because `ctx` is still available to the callee on an error, it is inadvisable to have a fallible function perform partial updates to its `ctx`. Prefer to move `ctx` mutation to an infallible function.

In practice `ctx` can be used for things that normally rely on global state, such as allocators or other app state.

### Allocators

Every container such as `Box` contains an allocator argument in its generics, which it will store. Generally, these allocators should be zero-sized, and at most the size of a pointer. Past that, the size of the `Box` on the stack more than doubles. Core does not provide a default allocator, but std does.

## Generics

Generics are defined on an item by suffixing the name with a list of arguments, delimited by square brackets. There are 4 types:
- Type: `T`
- Throw type: `<E>`
- Access: `#am`
- Constant: `const N: T`

Type, throw type and constant parameters can have a default by using ` = ...` afterward, but it must still be wildcarded if parameters are specified (see below.) Defaults take over when inference fails.

To do anything useful, you likely need to assert various properties of the type arguments. That is done with `@@Require`, which is a comma-separated list of `T: key Thing`. `key Thing` can be `iface Name`, `fn name(...)...`.

### Interfaces

`iface` is used to declare an interface, which can contain any number of function signatures and (unspecified) type aliases. Inside the `iface` declaration and any self-extensions, `Implr` is the type for which the interface is implemented for, and should be used as the type for `self` arguments.

An interface is implemented under one of 3 conditions, and the priority is ordered high-low:
- An `ext Type as Interface` block provides the necessary items. (Interfaces can be used as extension names.)
- The type's self-extension defines the necessary items.

### Marker Interfaces

A marker interface is a blockless interface with the `@@Marker("...")` attribute. What goes in the ellipses determines how it gets implemented.

- `"manual"` - it must be implemented by having an `ext Type as Interface;` for every type.
- `"auto-pos"` - it is implemented by default, but a type that has `ext Type as !Interface;` does not, nor does one that has a field/variant that does not implement the interface. If a type has fields that don't, but assertions can be made that it is acceptable, `ext Type as Interface;` forces it back on. Those familiar to Rust can see it as similar to auto traits.
- `"auto-neg"` - inverse of "auto-pos". Propagates trueness upward, and starts as false.
- Anything else is a compiler error.

Adding `"-unsafe"` to any of the modes requires the `unsafe` keyword before the extension block. Unsafe code should not rely on a non-unsafe marker trait for safety.

### Nesting

Type declaration items (e.g. structs, enums, type structs, etc.)

## Special Marker Interfaces

Special marker interfaces are interfaces defined by the compiler that have significant effects on capability. They are implicitly `@@Require`d when necessary in a signature, but you may have to `@@Require` them manually. They cannot be implemented or unimplemented on a type.

### `Owned`

`Owned` is auto-pos and signifies that a type will never contain a borrow. Having a non-`own` field in a struct will unimplement this interface.

`Owned` is required for a variable to be stored as `own` *and for a variable to be assigned to*.

This last fact is important; an assignment could lead to upcasting lifetimes of borrows, but the old lvalue and the rvalue must be moved and therefore must be owned.
### `Sized`

`Sized` is auto-pos and signifies that a type has a fixed size known at compile-time. A struct may have up to one field that may not be `Sized`, which causes the struct to not be `Sized`.

Rawptrs are always `Sized`.

`Sized` is required for a variable to be stored as `own` and for a variable to be assigned to.

### `Drop`

Unlike `Owned` and `Sized`, `Drop` may implicitly require when unnecessary, so it may be unrequired with `@@Require(T: iface ?Drop)`.

`Drop` is defined as requiring the `drop` function. `Drop` is only unimplemented if the `drop` function is disabled.

A variable cannot be dropped at the end of its scope unless it implements `Drop`. Be wary, as the lvalue of an assignment is returned, and usually immediately dropped.

## Operators

Writing my own code, I often found using arithmetic to be rare, and when I had to I often reached for the explicitly named ones. The language assumes users will prefer logic-based programs to math-based.

The major exceptions to the removed operators are `&&` and `||`, which are included for their ability to concisely express short circuiting.

Most operations fall into one of the following categories: `Wrapping`, `Saturating`, `Checked`, or `Strict`. In the case of `Strict`, those functions will throw `OverflowError`. `Checked` will return an `Option[T]` over the result.

One big distinction I wanted to make in Bullseye was value vs pointer equality. Different languages have it different ways, and sometimes you'd rather the one over the other. In Java, `==` is pointer equality, with value equality being a method. In Rust, it's the other way around. In Bullseye, it equality methodology is specified when you write `ptrEq` or `valEq`.

### Full list

*Exhaustive* list of current operators. More *may* be added in the future, but it is unlikely:

- Boolean: `||`, `&&`
- Access: `::`, `.`
- Ranges: `..`, `..=`
- Assignment: `=`, `&=`
- Error handling: `?`, `catch ...`, `unsafe catch!``
- Construction: `new`
- Conversion: `as`
- Pointer: `rawptr let`, `rawptr mut`

## Enums and dynamic dispatch

Enums are types that exist in one or more states, with each state being its own type. Enums can be `match`ed against, requiring exhaustive patterns. An enum is defined using the `enum` keyword and any set of type definitions. Unlike `struct`s, `enum` declarations are not self-extensions blocks. `enum` variants cannot be marked `hide`.

```
enum Option[T] {
    type struct Some = T;
    struct None;
}

ext[T] Option[T] {
    // Shortcut
    fn some(new this: Option, own val: T) return new Option {
        new (in this) Some(val) as Option;
        return;
    }
    
    const NONE: Option = new None as Option;
}
```

An `enum` can be created by using `as Enum` on one of its variant types.

A `match` statement is an exhaustive set of variable bindings to its variant types, like so:

```
own maybe: Option[I32] = new Option::some(10);
match maybe {
    Option::Some(let x) => @!Fmt::Println("{x}"),
    Option::None => @!Fmt::Println("None"),
}
```

You may also have conditional sub-bindings:

```
own maybe: Option[Option[()]] = new Option::some(Option::NONE);
match let maybe {
    Option::Some(Option::Some(let x)) => @!Fmt::Println("Some(Some({x}))"),
    Option::Some(Option::None) => @!Fmt::Println("Some(None)"),
    Option::None => @!Fmt::Println("None"),
}
```

## Type aliases

Type aliases are declared like `type Name = Alias;`. They are not types of their own, they only alias another type.

The `enum` declaration example uses `type struct`. This can be used almost identically as a normal type alias, but it creates a unique type. It can be constructed by using the type struct's name as a constructor function. All method calls and field accesses on a type struct forward to what it aliases.

## Attributes

You've seen many examples already, all of which use `@@Name`, optionally followed by a parenthesis-delimited argument group

Attributes work on fully parsed code and are only allowed to read, disable, or append. There are 5 types, run in this order:
- **Special** - given by the compiler. They execute whenever they want
- **Expanding** - transform tokens and insert them where the attribute was written. Syntax uses `@!` instead of `@@` and requires the parenthesis
- **Disabling** - disable items based on pre-checked input
- **Precheck** - append items to an outer context based on pre-checked input. On items that can be top-level, it can output extension blocks and non-field items to appear in the struct. On functions and other non-top-level items, it can output non-field items to the item or extension block containing it.
- **Livecheck** - like precheck, but can operate on both syntax and use the subscription-based live type checking API. If an item doesn't yet exist, it subscribes itself to that item becoming real. If an item gets appended by another macro, it gets queued for the next round, until there are no more queued items
- **Analysis** - no mutability, but gets to read finished output

## Core vs std philosophy

Core is the bare-bones types of the language: things like integer primitives. To be part of core, an item must be either
- Be impossible to declare by a user
- Be used by the compiler
- Be used by something else in core

Outside of core, everything must be user-replicable, even if that means code riddled with `unsafe`. The standard library exists for convenience atop core, so you can touch bare metal or gaze into the inner workings (I know I like to).