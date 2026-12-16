# for

`for name in values { … }` runs once per item of a list, range, dict or other sequence. The loop's name is a `const` for each round, and may take the item apart.

Spec: [4.4 for](../../../../docs/spec/04-control-flow.md#44-for). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-names](basic-names.kav) | basic | positive | for runs its body once for each item of a list, in order. |
| [forms-dict-pairs](forms-dict-pairs.kav) | forms | positive | for over a dict gives each key and value, in the order they were added. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | lists, ranges, enumerate, chars, tuples and a call's list |
| [forms-in-a-list-literal.cases.toml](forms-in-a-list-literal.cases.toml) | forms | positive, 5 rows | a `for` inside a list literal: among plain items and an `if`, over a range, a body with a `const`, a `for` and an `if` inside, taking tuples apart |
| [forms-list-and-record-patterns.cases.toml](forms-list-and-record-patterns.cases.toml) | forms | positive, 9 rows | a list with defaults, a rest and `_`; a record's and an anonymous record's fields; a dict's keys |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 18 rows | a const, a let changed before, a module constant, a field, a list's item, a slice, ranges of consts and of expressions, a call, a method, a sorted copy, a set, a dict's keys and values, an if, a match, `??`, two lists joined |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml × a list, `enumerate`, a dict's pairs, a list of tuples |
| [types-list-and-record-patterns.matrix.toml](types-list-and-record-patterns.matrix.toml) | types | positive, matrix | every type of values.toml taken out of a list, a default, a record, a dict, a list in a tuple |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 11 rows | in a for, two fors deep, over the outer item, in an if, an else, a match arm, a while, a block's value, a lambda, an if let, a catch handler |
| [nest-list-and-record-patterns.cases.toml](nest-list-and-record-patterns.cases.toml) | nest | positive, 6 rows | lists, records, dicts and tuples inside each other, with missing parts |
| [places-return-from-loop](places-return-from-loop.kav) | places | positive | A return inside a for loop in a function leaves the loop and the function. |
| [places-script](places-script.kav) | places | positive | A for loop runs at the top level of a script. |
| [places-list-and-record-patterns.cases.toml](places-list-and-record-patterns.cases.toml) | places | positive, 5 rows | in a list literal, under a label, in a function that returns, in a lambda, over a stream |
| [mix-nested-table](mix-nested-table.kav) | mix | positive | Two nested for loops build each line of a small times table. |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 14 rows | a dict of optionals with a guarded `match`, `try` and `fail` in error functions, a generic bound, a method, named arguments with defaults, union payloads, a frozen list, a set with `continue`, a spawned task, `enumerate` with an `if` in a template, a dict printed whole, `?.` on an optional field, a lambda over a local |
| [mix-in-a-list-literal.cases.toml](mix-in-a-list-literal.cases.toml) | mix | positive, 6 rows | a list literal's `for` with `try` in its body, a `match`, optionals and `??`, a record field under an `if`, inside a lambda, over a dict's pairs |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty and one-number ranges, empty text |
| [edges-list-and-record-patterns.cases.toml](edges-list-and-record-patterns.cases.toml) | edges | positive, 7 rows | an empty item, more items than names, an item that is `none`, an empty rest, a key past ASCII, frozen lists, a set |
| [edges-no-item-to-take-apart](edges-no-item-to-take-apart.kav) | edges | positive | Over an empty list, a pattern with defaults runs no round: the defaults are for an item's parts, not for a missing item. |
| [fails-count-past-the-largest-int](fails-count-past-the-largest-int.kav) | fails | failure | `9223372036854775806..infinity` panics when the count passes the largest `Int` |
| [fails-one-past-the-last-index](fails-one-past-the-last-index.kav) | fails | warning, failure | `0..=items.len()` warns, and its last round reads past the end |
| [fails-overflow-in-a-mapped-list-before-the-body](fails-overflow-in-a-mapped-list-before-the-body.kav) | fails | failure | the mapped list is built first, so its overflow panics before the body prints |
| [misuse-assign-loop-name](misuse-assign-loop-name.kav) | misuse | negative | The loop's name is a const for each round, so it can't be given a new value. |
| [misuse-in-outside-a-for](misuse-in-outside-a-for.kav) | misuse | negative | `in` belongs to `for` alone: `x in xs` in a condition is another language's habit, refused with `xs.contains(x)` |
| [recipes-average-and-best](recipes-average-and-best.kav) | recipes | positive | One for loop over a dict of scores adds them up and finds the best student. |
| [recipes-lines-of-a-csv](recipes-lines-of-a-csv.kav) | recipes | positive | Each line of a small table is split, and a list pattern names its cells, with defaults for the ones left out. |
| [stages-range-worked-out-while-running](stages-range-worked-out-while-running.kav) | stages | failure | A for over a range whose end is worked out while running is not checked for its rounds, so reading past a list's end panics in the round that does. |
| [conformance: a-known-loop-that-always-panics-is-an-error](../../../conformance/01-basics/a-known-loop-that-always-panics-is-an-error.kav) | stages | conformance | the same loop over known numbers is refused while compiling; already a conformance test, linked, not copied |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | a list of every type of values.toml × 7 layouts (body over lines, the list in parentheses, a method or `enumerate` on the next line, comments, `}` after the last statement, a block comment over lines in the header), pairwise |
| [layout-brace-on-the-next-line](layout-brace-on-the-next-line.kav) | layout | negative | the `{` on the line after the header ends the statement (1.1) |
| [layout-patterns-over-lines.cases.toml](layout-patterns-over-lines.cases.toml) | layout | positive, 6 rows | a list and a braces pattern over lines, with and without a last comma, with comments |
| n/a | chain | | `for` is a statement and gives no value (4.4); what it walks may be a chain, as the `inputs` rows `a-method-result` and `a-sorted-copy` show |
| [mix-combo-patterns.cases.toml](mix-combo-patterns.cases.toml) | mix | positive, 5 rows | the loop's name as a tuple inside `enumerate`'s pair, a record with a tuple field, records inside a record, a dict of records, a tuple of tuples with `_` |
| [misuse-combo-pattern-may-not-match.cases.toml](misuse-combo-pattern-may-not-match.cases.toml) | misuse | negative, 4 rows | a variant or a literal inside a tuple, a record pattern on optional items, a range in a field: `check` (1.12 gives no code) |
| [misuse-list-and-record-patterns.cases.toml](misuse-list-and-record-patterns.cases.toml) | misuse | negative, 7 rows | a range, a literal or a record's type name inside, a rest not last, a missing field, an optional used as a value, a name changed |
| [misuse-pattern-for-another-kind.cases.toml](misuse-pattern-for-another-kind.cases.toml) | misuse | negative, 5 rows | a list or tuple pattern on numbers, tuples, lists or records |
| [misuse-a-name-of-the-pattern-never-read](misuse-a-name-of-the-pattern-never-read.kav) | misuse | warning | A name a list pattern takes and the loop never reads is a warning; `_` skips the item. |
