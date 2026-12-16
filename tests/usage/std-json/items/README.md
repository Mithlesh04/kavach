# std.json.items

`json.items<T>(source) -> Stream<T> ! JsonError`: the items of the JSON array in `source`, a `Stream<Bytes>`, read and decoded one at a time as the stream reaches them, as `json.decode<T>` decodes them, with its named arguments. Only the item being read is in memory. Text that isn't one array, or an item that isn't a `T`, fails at that item, after the items before it were given; the failure goes to the `try` or `catch` of the statement that reads the stream (2.22). Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson), [2.22](../../../../docs/spec/02-types/22-streams.md).

The cases give lists of `Bytes` where the `Stream<Bytes>` goes, so none needs files or the network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-the-items](basic-count-the-items.kav) | basic | positive | the items of an array in two pieces, counted |
| [forms-unknown-ignored](forms-unknown-ignored.kav) | forms | positive | with `unknown: JsonUnknown.Ignore` |
| [forms-unknown-refused](forms-unknown-refused.kav) | forms | positive | with `unknown: JsonUnknown.Refuse`, after the item before it |
| n/a | layout | | one argument; line breaks change nothing |
| n/a | inputs | | a list of `Bytes`, the one source a case can give without files or the network; a parameter is in places |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | items of `Int`, `String`, `Bool` and `[Int]` |
| [nest-in-print-with-catch](nest-in-print-with-catch.kav) | nest | positive | inside print, with catch |
| [chain-filter-then-keep](chain-filter-then-keep.kav) | chain | positive | filtered and mapped as read, then kept |
| [places-function-taking-a-stream](places-function-taking-a-stream.kav) | places | positive | in a function that takes a `Stream<Bytes>` |
| [mix-optional-fields-in-a-for-loop.cases.toml](mix-optional-fields-in-a-for-loop.cases.toml) | mix | positive, 3 rows | a `for` over the items, a default and an optional, a guarded `match` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | an empty array, an item across pieces, one character a piece, a character split between pieces, white space |
| [edges-items-with-more-fields](edges-items-with-more-fields.kav) | edges | positive | unknown fields skipped, one cut between pieces |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | a read that can fail must be handled |
| [fails-bad-item-after-good-ones](fails-bad-item-after-good-ones.kav) | fails | failure | an item that isn't the type, after one that is |
| [recipes-count-big-orders](recipes-count-big-orders.kav) | recipes | positive | the big orders of an array that arrives in pieces |
| [recipes-units-in-an-export](recipes-units-in-an-export.kav) | recipes | positive | the units of a large export, read item by item |
| [recipes-first-failed-job](recipes-first-failed-job.kav) | recipes | positive | the first failed job of a large job list |
| n/a | stages | | nothing in it is known while compiling but `T`; the bytes arrive while running |
