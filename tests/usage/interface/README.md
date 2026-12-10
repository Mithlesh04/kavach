# interface

Interfaces people declare (`interface Describe { fn describe(self) -> String }`), the types that implement them, and interface values that hold any of those types (spec [2.8](../../../docs/spec/02-types/08-interfaces.md), [2.15](../../../docs/spec/02-types/15-interface-values.md)). The `is` check of 2.15 is in [operators/is](../operators/is/README.md).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [declare.cases.toml](declare.cases.toml) | declare | 5 rows | A record, an extended record, a union, an enum with values and `Int` implement one interface |
| [declare-layout.matrix.toml](declare-layout.matrix.toml) | declare | pairwise | Methods on lines, with blank lines, comments and doc comments, braces on a method's line, `self` on its own line; kept by `type T: I` and `extend T: I`; every type; 1, 2 and 4 methods (1.1) |
| [convert.cases.toml](convert.cases.toml) | convert | 7 rows | A list of interface values mapped, in a dict, an optional, a tuple; printed; back with `is` |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | 5 rows | Values whose types don't implement it |
| [ops.cases.toml](ops.cases.toml) | ops | 5 rows | `==` and `!=`: same type and equal values |
| n/a | literals | | An interface has no literals: its values are other types' values |
| n/a | limits | | An interface holds no value of its own |
| [implements/](implements/README.md) | item | 14 cases | `interface.implements`: `type T: I` and `extend T: I` |
