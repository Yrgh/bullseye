# Lexical

## Comments

Bullseye uses C-style comments. Line comments are written as `// ...`. Block comments are written as `/* ... */`. Nesting block comments is not detected, so `/* /* */ */` closes at the first closing, leaving `*/`.

## Keywords

| Keyword  | Uses                                                  | Defined in                                                                                   |
| -------- | ----------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `as`     | Conversions, extensions                               | [Lexical§Operators](#operators), [File structure§Extensions](./02-file-structure#extensions) |
| `array`  | Arrays, slices                                        | [Types§Primitives](./03-types#primitives)                                                    |
| `catch`  | Error capturing                                       | [Errors](./08-errors)                                                                        |
| `ctx`    | Function context                                      | [Functions§Context](./05-functions#context)                                                  |
| `drop`   | Value dropping                                        | [Ownership§Destruction](./06-ownership#destruction)                                          |
| `else`   | Control flow                                          | [Control flow](./04-control-flow)                                                            |
| `enum`   | Sum types                                             | [Types§Enums](./03-types#enums)                                                              |
| `ext`    | Extensions                                            | [File structure§Extensions](./02-file-structure#extensions)                                  |
| `fn`     | Functions                                             | [Functions](./05-functions)                                                                  |
| `if`     | Control flow                                          | [Control flow§Branching](./04-control-flow#branching)                                        |
| `iface`  | Interfaces                                            | [Types§Interfaces](./03-types#interfaces), [Generics§Interfaces](./07-generics#interfaces)   |
| `Implr`  | Referencing the implementor type in interfaces        | [Types§Interfaces](./03-types#interfaces)                                                    |
| `in`     | `in` statement                                        | [File structure§in statement](./02-file-structure#in-statement)                              |
| `let`    | Aliasing access mode                                  | [Ownership](./06-ownership)                                                                  |
| `mut`    | Mutable access mode                                   | [Ownership](./06-ownership)                                                                  |
| `new`    | Construction                                          | [Functions§Constructors](./05-functions#constructors)                                        |
| `null`   | Absence of value                                      | [Unsafe§Maybe-uninitialized](./09-unsafe#maybe-uninitialized)                                |
| `own`    | Value-own access mode                                 | [Ownership](./06-ownership)                                                                  |
| `pkg`    | Paths                                                 | [File structure§Paths](./02-file-structure#paths)                                            |
| `return` | Returning                                             | [Functions§Returning](./05-functions#returning)                                              |
| `self`   | Receivers                                             | [Functions§Methods](./05-functions#methods)                                                  |
| `struct` | Structs                                               | [Types§Structs](./03-types#structs)                                                          |
| `throw`  | Errors                                                | [Errors](./08-errors)                                                                        |
| `type`   | Type aliases, type structs                            | [Types§Aliases](./03-types#aliases)                                                          |
| `unsafe` | Code that can't be statically checked by the compiler | [Unsafe](./09-unsafe)                                                                        |
| `while`  | Loops                                                 | [Control flow§Loops](./04-control-flow#loops)                                                |
| `xcl`    | Owning borrow access moode                            | [Ownership](./06-ownership)                                                                  |

## Operators
