# File structure

A file has 4 components:
- The `in` statement, that identifies where in the namespace hierarchy the file lives.
- The `import` statements, that allow access to names without fully qualifying them.
- The primary item, with a name matching the file's. It can be a struct, group, enum, or iface.
- Any number of extension blocks.

## Paths

There are two types of paths: qualified and relative. Each element of a path is separated by two colons (`::`). Qualified paths start with `pkg::PackageName`. Relative paths start with either an imported name or a name 