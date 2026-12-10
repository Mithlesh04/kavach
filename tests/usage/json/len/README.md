# json.len

`j.len()` gives the items of an `Array` or the fields of an `Object`, and 0 for every other variant. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fields-of-an-object](basic-fields-of-an-object.kav) | basic | positive | The fields of an `Object` |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives an `Int`, never an optional; other variants are in edges |
| [nest-in-a-range](nest-in-a-range.kav) | nest | positive | The end of a range in a `for` |
| [chain-after-key-reads](chain-after-key-reads.kav) | chain | positive | At the end of key reads, a missing one too |
| [places-match-subject](places-match-subject.kav) | places | positive | The value a `match` compares |
| [mix-if-expression](mix-if-expression.kav) | mix | positive | Decides an `if` expression |
| [mix-while-with-continue.cases.toml](mix-while-with-continue.cases.toml) | mix | positive, 5 rows | Bounds a `while` loop that `continue`s past null names |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Empty, nested, null |
| [misuse-python-len](misuse-python-len.kav) | misuse | negative | Python's `len(doc)` |
| n/a | fails | | Reading a `Json` never fails (2.12): other variants give 0 |
| [recipes-page-summary](recipes-page-summary.kav) | recipes | positive | How many items a page of results shows |
| [recipes-cart-badge](recipes-cart-badge.kav) | recipes | positive | A cart badge from the number of items |
| [recipes-largest-table-in-a-dump](recipes-largest-table-in-a-dump.kav) | recipes | positive | The size of each part of a dump, and the largest |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |

Covered by conformance, not repeated: [json-len-counts-only-arrays-and-objects](../../../conformance/02-types/json-len-counts-only-arrays-and-objects.kav).
