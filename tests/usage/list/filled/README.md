# list.filled

`List<T, len: n>.filled(v: T) -> [T]<len: n>` makes a list of fixed length: exactly `n` items, each `v`. It never fails, so it needs no `try`, and `n` may be a number parameter. It is written with `List<…>`, as `[T]` in code is a list literal ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-blank-board](basic-blank-board.kav) | basic | positive | four zeros |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | const, expression, method result, text slice |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), 0, 1 and 3 items |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), 0, 1 and 3 items |
| [nest-in-record](nest-in-record.kav) | nest | positive | a record's fixed-length field |
| [chain-then-join](chain-then-join.kav) | chain | positive | filled, then join |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | a record's field set in a `for` loop, a value from a `match`, `swap` in `while`, optionals with `if let`, an error function with `try`, a task, a number parameter in an example, records summed into a dict, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | len 0 and 1, Unicode, empty lists, none, largest UInt8, tuples |
| [misuse-wrong-value-type](misuse-wrong-value-type.kav) | misuse | negative | text for a list of Int |
| n/a | fails | | it never fails while running |
| [recipes-tic-tac-toe-board](recipes-tic-tac-toe-board.kav) | recipes | positive | a game board of fixed size |
| [recipes-book-cinema-seats](recipes-book-cinema-seats.kav) | recipes | positive | a row of seats, some booked |
| [recipes-weekly-timesheet](recipes-weekly-timesheet.kav) | recipes | positive | hours per weekday, added up |
| n/a | stages | | `n` is a number in the type, always known while compiling (2.9); there is no running form to compare |
| [conformance: a-fixed-length-list-is-filled](../../../conformance/02-types/a-fixed-length-list-is-filled.kav) | basic | positive | filled with a number parameter |
