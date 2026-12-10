# list.index

`xs[i]` reads the item at position `i`, counting from 0, and `xs[#k]` the item `k` from the end. `xs[i] = v` sets one item of a `let` list. The position is an `Int`; a position out of range panics when it is worked out while running, and is a compile error when the compiler knows it (1.8). `xs.get(i)` is the form that gives `none` instead. Spec [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md), [2.2](../../../../docs/spec/02-types/02-collections.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-second-price](basic-second-price.kav) | basic | positive | `prices[1]` is the second item |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | from the start, `#1`, `#2`, read after `xs[i] = v` and after `xs[#1] = v` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a literal, a `const`, arithmetic, a call's result, `#` with arithmetic, a `let` changed in a loop |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | lists of `Int`, `Int8`, `Float`, `String`, `Bool`, `Char`, `Int?`, `[Int]`, a tuple |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | in arithmetic, a template, a list literal, an `if` condition, another index, a position from the length |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | then `upper`, `len`, `starts_with`, a text index, `split` |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | a function, a lambda, a `for` loop, a `match` arm, a spawned task, a function with a `require` |
| [mix-stops-in-a-while-loop](mix-stops-in-a-while-loop.kav) | mix | positive | records read by index in a `while`, a `match` with a guard, `break` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one item, `#len`, the last by length, Japanese and Korean text, the smallest `Int`, a list of 100 000 |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 3 rows | a text position, a `Float` position, setting an item of a `const` |
| [misuse-set-an-item-of-another-type](misuse-set-an-item-of-another-type.kav) | misuse | negative | text set into a list of `Int` |
| [fails-hash-before-the-first](fails-hash-before-the-first.kav) | fails | failure | `#k` worked out longer than the list panics |
| [recipes-middle-waiting-time](recipes-middle-waiting-time.kav) | recipes | positive | the middle of sorted waiting times, `none` for none |
| [recipes-duty-roster](recipes-duty-roster.kav) | recipes | positive | who is on duty each day, by index wrapping round |
| [recipes-tic-tac-toe-moves](recipes-tic-tac-toe-moves.kav) | recipes | positive | moves set by row and column, then a row checked |
| [stages-known-range-past-the-end](stages-known-range-past-the-end.kav) | stages | negative | a `for` over a known range past a known list is refused when compiling |
| n/a | layout | | made by the tool from the cases above; no line break changes an index |

Also in the list's dimension tables: reading by index in [ops.cases.toml](../ops.cases.toml), setting by index in [ops-change.cases.toml](../ops-change.cases.toml), a position worked out past the end or below 0 in [ops-panics.cases.toml](../ops-panics.cases.toml), and a known position past the end, `#0` and a written negative position in [ops-refused.cases.toml](../ops-refused.cases.toml). Conformance: [a-written-negative-index-is-an-error](../../../conformance/02-types/a-written-negative-index-is-an-error.kav).
