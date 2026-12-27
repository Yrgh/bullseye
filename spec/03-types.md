## Primitives

There are 5 supported integer sizes: 8, 16, 32, 64, and size. There are also signed and unsigned variants. For example, `USize` is a pointer-size unsigned integer. `I64` is a signed 64-bit integer. `U8` is a byte. While `-` is not an operator, it may be used in literals. Underscores (`_`) in the literal after the first digit are ignored.

There are 2 supported float sizes: 32 and 64. `Flt` is single-precision, `Dbl` is double-precision. Integer literals doo not coerce to floating-point values. Literals must have digits on both sides of the dot (`.1` and `1.` are not valid), and exponent notation is (currently) not supported (`1.0e-1` is not valid).

`Bool`s represent a true/false state, with literals being `true` and `false`. 

Arrays (fixed-size) are written `array<T; N>` and slices (ranges of an unknown number of contiguous elements) are written `array<T; ..>`. Array literals are written `array<expr1, expr2, ...>` or as `array<expr1; N>`.

## Structs

Structs are user-defined types containing some number of fields that behave and are defined 