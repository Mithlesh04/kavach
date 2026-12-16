# list.remove_many

`xs.remove_many(places) -> [T]` takes out the items at several positions, a list (`[1, 3]`) or a range (`0..2`, `1..=3`), and gives them back in the order of `places`. Every position means the list as it was before the call. One out of range, or given twice, panics and takes nothing. It changes the list, so it needs a `let`; its result may be left unused ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-serve-two-people](basic-serve-two-people.kav) | basic | positive | two of four people leave the queue |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | the positions as a list, a list of one, a list in no order, a range with and without its end |
| [forms-alone-on-a-line](forms-alone-on-a-line.kav) | forms | positive | the result left unused |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | positions from a const, sums, a call, a range of variables or the last two; on an item, a dict's entry and a field |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every type of values.toml × one position, backwards, a range, every item, pairwise |
| [types-kinds-of-items.cases.toml](types-kinds-of-items.cases.toml) | types | positive, 5 rows | optionals, tuples, dicts, sets and a union's values |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | inside a template, a condition, another list's `push`, a list literal |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `sort`, `map` then `join`, `sum`, an index, `first` |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a `while` loop, a task, a `match` arm, a module constant's function, a lambda |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 6 rows | two positions found with `if let`, an error of the function's own, a generic function, a `for` over the same list, copies and a frozen value, `+=` with what came out |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | every item, an empty list, no positions, an empty range at the end, one item, both ends, equal items, many scripts, a full limited list |
| [edges-the-result-has-no-limit](edges-the-result-has-no-limit.kav) | edges | positive | the result has no limit, the list keeps its own |
| [edges-a-thousand-items](edges-a-thousand-items.kav) | edges | positive | every other of 1 000 items |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 5 rows | on a `const`, one number, two numbers, a value, JavaScript's `splice` |
| [misuse-on-a-call-result](misuse-on-a-call-result.kav) | misuse | negative | on a list no variable holds |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | a position past the end, below zero, given twice |
| [fails-a-range-past-the-end](fails-a-range-past-the-end.kav) | fails | failure | a range that runs past the end |
| [fails-a-missing-dict-entry](fails-a-missing-dict-entry.kav) | fails | failure | on a dict's entry that isn't there |
| [recipes-clear-finished-tasks](recipes-clear-finished-tasks.kav) | recipes | positive | finished tasks move to an archive |
| [recipes-deal-hands](recipes-deal-hands.kav) | recipes | positive | each player is dealt three cards |
| [stages-known-positions.cases.toml](stages-known-positions.cases.toml) | stages | negative, 4 rows | known positions that are certain to be wrong are compile errors |
| [conformance: remove-many-positions-are-from-before-the-call](../../../conformance/02-types/remove-many-positions-are-from-before-the-call.kav) | basic | conformance | beside two calls of `remove`, which see the items already moved |
| [conformance: a-fixed-length-list-has-no-remove-or-insert](../../../conformance/02-types/a-fixed-length-list-has-no-remove-or-insert.kav) | misuse | conformance | on a list of fixed length |
